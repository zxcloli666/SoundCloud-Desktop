import { appendFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { bytesToMib } from './active_mode.mjs';
import { sleep } from './cdp.mjs';
import { readCpuNs } from './cpu.mjs';
import { killChild, makeTempDir, removeDirSafe, spawnHostProcess } from './launch.mjs';
import { buildMiniPlayerSummary, computeCpuDelta, parsePaintLine } from './miniplayer_stats.mjs';
import { sampleProcesses, snapshotWebkitPids } from './proc.mjs';
import { connectHostRpc, seedTempDataDir, startStubApi } from './stub_api.mjs';

const CSV_HEADER =
  'elapsed_s,phase,cpu_host_pct,cpu_total_pct,host_rss_mib,webkit_rss_mib,total_rss_mib,host_fp_mib,webkit_fp_mib,total_fp_mib,webkit_content_count,proc_count,paints_total\n';

export async function runMiniPlayerMode(opts) {
  if (!opts.shellBin) throw new Error('Pass --shell-bin <path to scd-native-dev>');
  mkdirSync(opts.outDir, { recursive: true });
  const prefix = opts.name || `miniplayer-${opts.miniMode}-${Math.round(opts.durationSec / 60)}m`;
  const csvPath = join(opts.outDir, `${prefix}.csv`);
  const summaryPath = join(opts.outDir, `${prefix}-summary.json`);
  const dataDir = makeTempDir('scd-soak-miniplayer-');
  const paints = [];
  const samples = [];
  const signal = { stopped: false };
  const onSig = () => {
    signal.stopped = true;
  };
  process.on('SIGINT', onSig);
  process.on('SIGTERM', onSig);
  writeFileSync(csvPath, CSV_HEADER);

  let stub = null;
  let shell = null;
  let rpc = null;

  try {
    const { wav, tracks, artworks } = seedTempDataDir(dataDir);
    stub = await startStubApi(wav, artworks);
    const baselineWebkitPids = await snapshotWebkitPids();
    const env = {
      SC_DEV_API: stub.base,
      RUST_LOG: 'info,scd_shell_native::miniplayer_paint=debug',
    };
    if (process.env.SCD_SURFACE_PACER) env.SCD_SURFACE_PACER = process.env.SCD_SURFACE_PACER;
    if (process.env.SCD_DEV_DUMP_MINI_PNG) {
      env.SCD_DEV_DUMP_MINI_PNG = process.env.SCD_DEV_DUMP_MINI_PNG;
    }
    const shellArgs = ['--data-dir', dataDir, '--silent'];
    if (opts.themeDir) shellArgs.push('--theme-dir', opts.themeDir);
    shell = await spawnHostProcess(opts.shellBin, shellArgs, env, 60000);

    let deckLoaded = false;
    let stderrBuf = '';
    shell.child.stderr?.on('data', (chunk) => {
      stderrBuf += chunk.toString('utf8');
      const lines = stderrBuf.split('\n');
      stderrBuf = lines.pop() ?? '';
      for (const line of lines) {
        if (line.includes('[Deck] loaded ')) deckLoaded = true;
        const parsed = parsePaintLine(line);
        if (parsed) paints.push(parsed);
      }
    });

    rpc = await connectHostRpc(shell.url);
    for (let i = 0; i < 40; i++) {
      const st = await rpc.call('auth.status', null).catch(() => null);
      if (st?.validated) break;
      await sleep(150);
    }

    await rpc.call('player.set_volume', { volume: 0 });
    await rpc.call('player.set_repeat', { mode: 'all' });
    await rpc.call('player.play', { track: tracks[0], queue: tracks });
    for (let i = 0; i < 60 && !deckLoaded; i++) await sleep(150);
    await sleep(1000);

    await rpc.call('settings.desktop_patch', { miniPlayerGameLook: opts.miniLook });
    await rpc.call('miniplayer.set_mode', { mode: opts.miniMode });
    await rpc.call('miniplayer.open', null);
    await sleep(2000);

    const probeProc = () =>
      sampleProcesses({
        rootPid: shell.pid,
        dataDir,
        hostPort: shell.port,
        binName: shell.binName,
        baselineWebkitPids,
      });

    const mainOpenProc = await probeProc();
    const wcMainOpen = mainOpenProc.counts.webkit_content;
    console.log(
      `[main_open+mini_open] wc=${wcMainOpen} rss=${bytesToMib(mainOpenProc.totalRssBytes)}MiB fp=${bytesToMib(mainOpenProc.totalFpBytes)}MiB`,
    );

    await rpc.call('tray.hide_window', null);
    await sleep(8000);

    let prevCpu = readCpuNs((await probeProc()).processes.map((p) => p.pid));
    let prevWall = process.hrtime.bigint();
    const playStartMs = Date.now();
    const playPaintStart = paints.length;

    const record = async (elapsedSec, phase) => {
      const proc = await probeProc();
      const pids = proc.processes.map((p) => p.pid);
      const nowCpu = readCpuNs(pids);
      const nowWall = process.hrtime.bigint();
      const cpu = computeCpuDelta(prevCpu, nowCpu, pids, shell.pid, Number(nowWall - prevWall));
      prevCpu = nowCpu;
      prevWall = nowWall;

      const wkRss = proc.byKindRss.webkit_content + proc.byKindRss.webkit_network + proc.byKindRss.webkit_gpu;
      const wkFp = proc.byKindFp.webkit_content + proc.byKindFp.webkit_network + proc.byKindFp.webkit_gpu;
      const row = {
        elapsed_s: Math.round(elapsedSec),
        phase,
        cpu_host_pct: cpu.hostPct,
        cpu_total_pct: cpu.totalPct,
        host_rss_mib: bytesToMib(proc.byKindRss.host),
        webkit_rss_mib: bytesToMib(wkRss),
        total_rss_mib: bytesToMib(proc.totalRssBytes),
        host_fp_mib: bytesToMib(proc.byKindFp.host),
        webkit_fp_mib: bytesToMib(wkFp),
        total_fp_mib: bytesToMib(proc.totalFpBytes),
        webkit_content_count: proc.counts.webkit_content,
        proc_count: proc.processes.length,
        paints_total: paints.length,
      };
      samples.push(row);
      appendFileSync(csvPath, `${Object.values(row).join(',')}\n`);
      console.log(
        `[${row.elapsed_s}s ${phase}] cpu=${row.cpu_total_pct}%(host=${row.cpu_host_pct}%) rss=${row.total_rss_mib}MiB fp=${row.total_fp_mib}MiB wc=${row.webkit_content_count} paints=${row.paints_total}`,
      );
    };

    const runLoop = async (durationSec, phase) => {
      const loopStart = Date.now();
      let nextTick = loopStart + opts.intervalSec * 1000;
      while (!signal.stopped && Date.now() - loopStart < durationSec * 1000) {
        await sleep(Math.max(50, Math.min(500, nextTick - Date.now())));
        if (!signal.stopped && Date.now() >= nextTick) {
          await record((Date.now() - playStartMs) / 1000, phase);
          nextTick += opts.intervalSec * 1000;
        }
      }
    };

    await runLoop(opts.durationSec, 'playing');
    const playEndMs = Date.now();
    const playPaints = paints.slice(playPaintStart);

    let pausePaints = [];
    if (!signal.stopped && opts.pauseSec > 0) {
      await rpc.call('player.pause', null);
      await sleep(3000);
      const pausePaintStart = paints.length;
      prevCpu = readCpuNs((await probeProc()).processes.map((p) => p.pid));
      prevWall = process.hrtime.bigint();
      await runLoop(opts.pauseSec, 'paused');
      pausePaints = paints.slice(pausePaintStart);
    }

    const summary = buildMiniPlayerSummary({
      opts,
      playSec: (playEndMs - playStartMs) / 1000,
      wcMainOpen,
      playRows: samples.filter((r) => r.phase === 'playing'),
      pauseRows: samples.filter((r) => r.phase === 'paused'),
      playPaints,
      pausePaints,
      csvPath,
      summaryPath,
    });
    writeFileSync(summaryPath, JSON.stringify(summary, null, 2));
    console.log(JSON.stringify(summary, null, 2));
  } finally {
    process.off('SIGINT', onSig);
    process.off('SIGTERM', onSig);
    if (rpc) await rpc.call('miniplayer.close', null).catch(() => {});
    await sleep(400);
    killChild(shell?.child);
    if (stub) await stub.close().catch(() => {});
    await sleep(400);
    removeDirSafe(dataDir);
  }
}
