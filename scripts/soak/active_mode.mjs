import { appendFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { CdpClient, sleep, waitForPageTarget } from './cdp.mjs';
import { renderActiveCharts } from './chart.mjs';
import { diffHeapSnapshots } from './heap.mjs';
import {
  detectBrave,
  killChild,
  makeTempDir,
  removeDirSafe,
  spawnHeadlessBrave,
  spawnHostProcess,
} from './launch.mjs';
import { sampleProcesses } from './proc.mjs';
import { runWalkCycle, waitForAppReady } from './walk.mjs';

export function bytesToMib(bytes) {
  return Math.round((bytes / (1024 * 1024)) * 100) / 100;
}

function csvEscape(val) {
  const s = String(val);
  return s.includes(',') || s.includes('"') ? `"${s.replaceAll('"', '""')}"` : s;
}

export function formatSummary(title, metrics, rssMetrics, extra) {
  const lines = [`=== ${title} ===`];
  for (const [k, v] of Object.entries(extra)) lines.push(`${k}: ${v}`);
  let overallFlat = true;
  for (const [key, s] of Object.entries(metrics)) {
    if (s.verdict !== 'FLAT') overallFlat = false;
    const rssKey = key.replace('_fp_mib', '_rss_mib');
    const rs = rssMetrics?.[rssKey];
    const rssNote = rs ? `  | rss=${rs.start}->${rs.warm}->${rs.end}` : '';
    lines.push(
      `  ${key.padEnd(24)} start=${s.start}  warm=${s.warm}  end=${s.end}  slope=${s.slopePerHour}/h  [${s.verdict}]${rssNote}`,
    );
  }
  lines.push(`verdict: ${overallFlat ? 'FLAT' : 'GROWING'}`);
  return { overallFlat, text: lines.join('\n') };
}

function makePauseGate() {
  let paused = false;
  const waiters = [];
  return {
    pause() { paused = true; },
    resume() { paused = false; while (waiters.length > 0) waiters.shift()(); },
    async waitClear() { if (paused) await new Promise((r) => waiters.push(r)); },
  };
}

export async function runActive(opts) {
  if (!opts.previewBin) throw new Error('Pass --preview-bin <path to preview binary>');
  mkdirSync(opts.outDir, { recursive: true });
  const prefix = opts.name || `active-${Math.round(opts.durationSec / 60)}m`;
  const csvPath = join(opts.outDir, `${prefix}.csv`);
  const summaryPath = join(opts.outDir, `${prefix}-summary.json`);
  const bravePath = detectBrave(opts.brave);
  const profileDir = makeTempDir('scd-soak-brave-');

  let host = null;
  let brave = null;
  let cdp = null;
  const signal = { stopped: false };
  const onSig = () => {
    signal.stopped = true;
  };
  process.on('SIGINT', onSig);
  process.on('SIGTERM', onSig);

  const header =
    'elapsed_s,timestamp,route,cycle,metric_kind,host_fp_mib,browser_fp_mib,renderer_fp_mib,gpu_fp_mib,utility_fp_mib,total_fp_mib,host_rss_mib,browser_rss_mib,renderer_rss_mib,gpu_rss_mib,utility_rss_mib,total_rss_mib,total_compressed_mib,js_heap_used_mib,js_heap_total_mib,dom_nodes,js_listeners,proc_count';
  writeFileSync(csvPath, `${header}\n`);
  const rows = [];
  const walkStats = { cycles: 0, routesVisited: new Set() };
  const gate = makePauseGate();
  let snapAPath = null;
  let snapATime = null;
  let snapBPath = null;
  let heapDiffText = null;

  try {
    host = await spawnHostProcess(opts.previewBin, [], { SCD_PREVIEW_REPEAT: 'all' });
    brave = await spawnHeadlessBrave({
      bravePath,
      profileDir,
      durationSec: opts.durationSec,
      useGpu: opts.useGpu,
    });
    const pageTarget = await waitForPageTarget(brave.debugPort);
    cdp = await CdpClient.connect(pageTarget.webSocketDebuggerUrl);
    await cdp.send('Page.enable');
    await cdp.send('Runtime.enable');
    await cdp.send('Performance.enable');
    await cdp.send('HeapProfiler.enable');
    await cdp.send('Page.navigate', { url: host.url });
    await waitForAppReady(cdp);
    const sceneDeadline = Date.now() + 15000;
    let sceneState = null;
    while (Date.now() < sceneDeadline) {
      sceneState = await cdp.evalJs(`(() => {
        const el = document.querySelector('[data-ui="deck-scene"]');
        const canvas = el?.querySelector('canvas');
        return {
          route: window.location.pathname,
          live: el?.getAttribute('data-live') ?? null,
          canvasW: canvas?.width ?? 0,
          canvasH: canvas?.height ?? 0,
        };
      })()`, false).catch(() => null);
      if (sceneState?.live === 'true' && sceneState.canvasW > 0) break;
      await sleep(300);
    }
    await sleep(600);
    if (opts.homeShot) {
      const shot = await cdp.send('Page.captureScreenshot', { format: 'png' });
      writeFileSync(opts.homeShot, Buffer.from(shot.data, 'base64'));
      console.log(
        `[shot] ${opts.homeShot} route=${sceneState?.route} deck-scene data-live=${sceneState?.live} canvas=${sceneState?.canvasW}x${sceneState?.canvasH}`,
      );
    }

    const startedAt = Date.now();
    const walkLoop = (async () => {
      while (!signal.stopped) {
        try {
          await runWalkCycle(cdp, signal, walkStats, gate);
        } catch (err) {
          if (!signal.stopped) console.error(`[walk] ${err.message}`);
          await sleep(1000);
        }
      }
    })();

    const takeSample = async (elapsedSec) => {
      gate.pause();
      await sleep(250);
      try {
        const mem = await cdp.collectMetrics();
        const proc = await sampleProcesses({
          rootPid: host.pid,
          bravePid: brave.child.pid,
          profileDir,
          hostPort: host.port,
          binName: host.binName,
        });
        const row = {
          elapsed_s: Math.round(elapsedSec),
          timestamp: new Date().toISOString(),
          route: mem.route,
          cycle: walkStats.cycles,
          metric_kind: proc.metricKind,
          host_fp_mib: bytesToMib(proc.byKindFp.host),
          browser_fp_mib: bytesToMib(proc.byKindFp.browser),
          renderer_fp_mib: bytesToMib(proc.byKindFp.renderer),
          gpu_fp_mib: bytesToMib(proc.byKindFp.gpu),
          utility_fp_mib: bytesToMib(proc.byKindFp.utility),
          total_fp_mib: bytesToMib(proc.totalFpBytes),
          host_rss_mib: bytesToMib(proc.byKindRss.host),
          browser_rss_mib: bytesToMib(proc.byKindRss.browser),
          renderer_rss_mib: bytesToMib(proc.byKindRss.renderer),
          gpu_rss_mib: bytesToMib(proc.byKindRss.gpu),
          utility_rss_mib: bytesToMib(proc.byKindRss.utility),
          total_rss_mib: bytesToMib(proc.totalRssBytes),
          total_compressed_mib: bytesToMib(proc.totalExtraBytes),
          js_heap_used_mib: bytesToMib(mem.jsHeapUsedBytes),
          js_heap_total_mib: bytesToMib(mem.jsHeapTotalBytes),
          dom_nodes: mem.domNodes,
          js_listeners: mem.jsListeners,
          proc_count: proc.processes.length,
        };
        rows.push(row);
        appendFileSync(
          csvPath,
          [
            row.elapsed_s, row.timestamp, csvEscape(row.route), row.cycle, row.metric_kind,
            row.host_fp_mib, row.browser_fp_mib, row.renderer_fp_mib, row.gpu_fp_mib, row.utility_fp_mib, row.total_fp_mib,
            row.host_rss_mib, row.browser_rss_mib, row.renderer_rss_mib, row.gpu_rss_mib, row.utility_rss_mib, row.total_rss_mib,
            row.total_compressed_mib, row.js_heap_used_mib, row.js_heap_total_mib, row.dom_nodes, row.js_listeners, row.proc_count,
          ].join(',') + '\n',
        );
        console.log(
          `[${row.elapsed_s}s] route=${row.route} cycle=${row.cycle} fp=${row.total_fp_mib}MiB(host=${row.host_fp_mib} rend=${row.renderer_fp_mib}) rss=${row.total_rss_mib}MiB comp=${row.total_compressed_mib}MiB heap=${row.js_heap_used_mib}MiB dom=${row.dom_nodes} lis=${row.js_listeners}`,
        );

        const warmThresholdSec = Math.min(opts.warmupMin * 60, Math.floor(opts.durationSec / 3));
        const warmRow = rows.find((r) => r.elapsed_s >= warmThresholdSec);
        const grewAfterWarm =
          warmRow &&
          (row.js_heap_used_mib - warmRow.js_heap_used_mib > 3 ||
            row.dom_nodes - warmRow.dom_nodes > 250 ||
            row.js_listeners - warmRow.js_listeners > 100);

        if (!snapAPath && row.elapsed_s >= warmThresholdSec && (opts.forceSnapshots || grewAfterWarm)) {
          const snapDir = join(opts.outDir, 'snapshots');
          mkdirSync(snapDir, { recursive: true });
          snapAPath = join(snapDir, `${prefix}-snap-a.heapsnapshot`);
          await cdp.takeHeapSnapshot(snapAPath);
          snapATime = row.elapsed_s;
          console.log(`[heap] captured snapshot A at ${snapATime}s -> ${snapAPath}`);
        } else if (
          snapAPath &&
          !snapBPath &&
          row.elapsed_s - snapATime >=
            Math.min(opts.snapshotGapSec, Math.max(120, opts.durationSec - snapATime - opts.intervalSec))
        ) {
          const snapDir = join(opts.outDir, 'snapshots');
          snapBPath = join(snapDir, `${prefix}-snap-b.heapsnapshot`);
          await cdp.takeHeapSnapshot(snapBPath);
          console.log(`[heap] captured snapshot B at ${row.elapsed_s}s -> ${snapBPath}`);
        }
      } finally {
        gate.resume();
      }
    };

    await takeSample(0);
    let nextTick = startedAt + opts.intervalSec * 1000;
    while (!signal.stopped) {
      const elapsedSec = (Date.now() - startedAt) / 1000;
      if (elapsedSec >= opts.durationSec) break;
      const waitMs = Math.min(500, Math.max(50, nextTick - Date.now()));
      await sleep(waitMs);
      if (Date.now() >= nextTick && !signal.stopped) {
        await takeSample((Date.now() - startedAt) / 1000);
        nextTick += opts.intervalSec * 1000;
      }
    }

    signal.stopped = true;
    gate.resume();
    await walkLoop.catch(() => {});

    if (snapAPath && !snapBPath && !cdp.closed) {
      const snapDir = join(opts.outDir, 'snapshots');
      snapBPath = join(snapDir, `${prefix}-snap-b.heapsnapshot`);
      await cdp.takeHeapSnapshot(snapBPath).catch(() => {
        snapBPath = null;
      });
    }
    if (snapAPath && snapBPath) {
      const diff = diffHeapSnapshots(snapAPath, snapBPath);
      heapDiffText = diff.text;
      writeFileSync(join(opts.outDir, `${prefix}-heap-diff.txt`), `${heapDiffText}\n`);
    }
  } finally {
    process.off('SIGINT', onSig);
    process.off('SIGTERM', onSig);
    cdp?.close();
    killChild(brave?.child);
    killChild(host?.child);
    await sleep(600);
    removeDirSafe(profileDir);
  }

  const { metrics, rssMetrics, charts } = renderActiveCharts(rows, opts.outDir, prefix, opts.warmupMin);
  const summary = formatSummary(prefix, metrics, rssMetrics, {
    mode: 'active',
    metric_kind: rows[0]?.metric_kind || 'phys_footprint',
    samples: rows.length,
    cycles: walkStats.cycles,
    routes_visited: walkStats.routesVisited.size,
    csv: csvPath,
  });
  writeFileSync(
    summaryPath,
    JSON.stringify(
      {
        mode: 'active',
        metricKind: rows[0]?.metric_kind || 'phys_footprint',
        prefix,
        samples: rows.length,
        cycles: walkStats.cycles,
        routesVisited: Array.from(walkStats.routesVisited),
        csv: csvPath,
        charts,
        metrics,
        rssMetrics,
        verdict: summary.overallFlat ? 'FLAT' : 'GROWING',
        heapDiff: heapDiffText,
      },
      null,
      2,
    ),
  );
  console.log(summary.text);
  if (heapDiffText) console.log(`\n${heapDiffText}`);
}
