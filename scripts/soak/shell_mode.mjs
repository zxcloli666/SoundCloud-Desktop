import { appendFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { bytesToMib, formatSummary } from './active_mode.mjs';
import { sleep } from './cdp.mjs';
import { renderShellCharts } from './chart.mjs';
import { killChild, makeTempDir, removeDirSafe, spawnHostProcess } from './launch.mjs';
import { sampleProcesses, snapshotWebkitPids } from './proc.mjs';
import { connectHostRpc, seedTempDataDir, startStubApi } from './stub_api.mjs';

export async function runShellMode(opts) {
  if (!opts.shellBin) throw new Error('Pass --shell-bin <path to shell binary>');
  mkdirSync(opts.outDir, { recursive: true });
  const isTray = opts.mode === 'tray';
  const prefix = opts.name || `${opts.mode}-${Math.round(opts.durationSec / 60)}m`;
  const csvPath = join(opts.outDir, `${prefix}.csv`);
  const summaryPath = join(opts.outDir, `${prefix}-summary.json`);
  const dataDir = makeTempDir('scd-soak-data-');

  let stub = null;
  let shell = null;
  let rpc = null;
  const signal = { stopped: false };
  const onSig = () => {
    signal.stopped = true;
  };
  process.on('SIGINT', onSig);
  process.on('SIGTERM', onSig);

  const header =
    'elapsed_s,timestamp,phase,metric_kind,host_fp_mib,webkit_content_fp_mib,webkit_network_fp_mib,webkit_gpu_fp_mib,other_fp_mib,total_fp_mib,host_rss_mib,webkit_content_rss_mib,webkit_network_rss_mib,webkit_gpu_rss_mib,other_rss_mib,total_rss_mib,host_compressed_mib,webkit_content_compressed_mib,total_compressed_mib,webkit_content_count,proc_count';
  writeFileSync(csvPath, `${header}\n`);
  const rows = [];

  try {
    const { wav, tracks, artworks } = seedTempDataDir(dataDir);
    stub = await startStubApi(wav, artworks);
    const baselineWebkitPids = await snapshotWebkitPids();
    shell = await spawnHostProcess(
      opts.shellBin,
      ['--data-dir', dataDir, '--silent'],
      { SC_DEV_API: stub.base },
      60000,
    );
    rpc = await connectHostRpc(shell.url);

    for (let i = 0; i < 40; i++) {
      const st = await rpc.call('auth.status', null).catch(() => null);
      if (st?.validated) break;
      await sleep(150);
    }
    await rpc.call('player.set_volume', { volume: 0 });
    await rpc.call('player.set_repeat', { mode: 'all' });
    await rpc.call('player.play', { track: tracks[0], queue: tracks });
    await sleep(10000);

    const record = async (elapsedSec, phase) => {
      const proc = await sampleProcesses({
        rootPid: shell.pid,
        dataDir,
        hostPort: shell.port,
        binName: shell.binName,
        baselineWebkitPids,
      });
      const row = {
        elapsed_s: Math.round(elapsedSec),
        timestamp: new Date().toISOString(),
        phase,
        metric_kind: proc.metricKind,
        host_fp_mib: bytesToMib(proc.byKindFp.host),
        webkit_content_fp_mib: bytesToMib(proc.byKindFp.webkit_content),
        webkit_network_fp_mib: bytesToMib(proc.byKindFp.webkit_network),
        webkit_gpu_fp_mib: bytesToMib(proc.byKindFp.webkit_gpu),
        other_fp_mib: bytesToMib(proc.byKindFp.other + proc.byKindFp.browser + proc.byKindFp.utility),
        total_fp_mib: bytesToMib(proc.totalFpBytes),
        host_rss_mib: bytesToMib(proc.byKindRss.host),
        webkit_content_rss_mib: bytesToMib(proc.byKindRss.webkit_content),
        webkit_network_rss_mib: bytesToMib(proc.byKindRss.webkit_network),
        webkit_gpu_rss_mib: bytesToMib(proc.byKindRss.webkit_gpu),
        other_rss_mib: bytesToMib(proc.byKindRss.other + proc.byKindRss.browser + proc.byKindRss.utility),
        total_rss_mib: bytesToMib(proc.totalRssBytes),
        host_compressed_mib: bytesToMib(proc.byKindExtra.host),
        webkit_content_compressed_mib: bytesToMib(proc.byKindExtra.webkit_content),
        total_compressed_mib: bytesToMib(proc.totalExtraBytes),
        webkit_content_count: proc.counts.webkit_content,
        proc_count: proc.processes.length,
      };
      rows.push(row);
      appendFileSync(
        csvPath,
        [
          row.elapsed_s,
          row.timestamp,
          row.phase,
          row.metric_kind,
          row.host_fp_mib,
          row.webkit_content_fp_mib,
          row.webkit_network_fp_mib,
          row.webkit_gpu_fp_mib,
          row.other_fp_mib,
          row.total_fp_mib,
          row.host_rss_mib,
          row.webkit_content_rss_mib,
          row.webkit_network_rss_mib,
          row.webkit_gpu_rss_mib,
          row.other_rss_mib,
          row.total_rss_mib,
          row.host_compressed_mib,
          row.webkit_content_compressed_mib,
          row.total_compressed_mib,
          row.webkit_content_count,
          row.proc_count,
        ].join(',') + '\n',
      );
      console.log(
        `[${row.elapsed_s}s] phase=${row.phase} fp=${row.total_fp_mib}MiB(host=${row.host_fp_mib} wc=${row.webkit_content_fp_mib}(n=${row.webkit_content_count}) net=${row.webkit_network_fp_mib} gpu=${row.webkit_gpu_fp_mib}) rss=${row.total_rss_mib}MiB comp=${row.total_compressed_mib}MiB`,
      );
    };

    if (isTray) {
      await record(0, 'pre_hide');
      await rpc.call('tray.hide_window', null);
      await sleep(5000);
    }

    const startedAt = Date.now();
    const phase = isTray ? 'tray_hidden' : 'shown_idle';
    await record(isTray ? 5 : 0, phase);

    let nextTick = startedAt + opts.intervalSec * 1000;
    while (!signal.stopped) {
      const elapsedSec = (Date.now() - startedAt) / 1000;
      if (elapsedSec >= opts.durationSec) break;
      const waitMs = Math.min(500, Math.max(50, nextTick - Date.now()));
      await sleep(waitMs);
      if (Date.now() >= nextTick && !signal.stopped) {
        await record((Date.now() - startedAt) / 1000, phase);
        nextTick += opts.intervalSec * 1000;
      }
    }
  } finally {
    process.off('SIGINT', onSig);
    process.off('SIGTERM', onSig);
    if (rpc) await rpc.call('tray.quit', null).catch(() => {});
    await sleep(600);
    killChild(shell?.child);
    if (stub) await stub.close().catch(() => {});
    await sleep(500);
    removeDirSafe(dataDir);
  }

  const chartRows = isTray ? rows.filter((r) => r.phase !== 'pre_hide') : rows;
  const { metrics, rssMetrics, charts } = renderShellCharts(
    chartRows.length >= 2 ? chartRows : rows,
    opts.outDir,
    prefix,
    opts.warmupMin,
  );
  const summary = formatSummary(prefix, metrics, rssMetrics, {
    mode: opts.mode,
    metric_kind: rows[0]?.metric_kind || 'phys_footprint',
    samples: rows.length,
    csv: csvPath,
  });
  writeFileSync(
    summaryPath,
    JSON.stringify(
      {
        mode: opts.mode,
        metricKind: rows[0]?.metric_kind || 'phys_footprint',
        prefix,
        samples: rows.length,
        csv: csvPath,
        charts,
        metrics,
        rssMetrics,
        verdict: summary.overallFlat ? 'FLAT' : 'GROWING',
      },
      null,
      2,
    ),
  );
  console.log(summary.text);
}
