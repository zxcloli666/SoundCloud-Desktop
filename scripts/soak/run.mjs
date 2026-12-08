import { mkdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { formatSummary, runActive } from './active_mode.mjs';
import { renderActiveCharts, renderShellCharts } from './chart.mjs';
import { diffHeapSnapshots } from './heap.mjs';
import { runShellMode } from './shell_mode.mjs';

const DEFAULT_OUT = '/Users/loli/Developer/SoundCloud/.desktop-rewrite/soak';
const STRING_COLS = new Set(['timestamp', 'route', 'phase', 'metric_kind']);

function parseArgs(argv) {
  const mode = argv[0];
  const opts = {
    mode,
    durationSec: 900,
    intervalSec: 60,
    warmupMin: 15,
    outDir: DEFAULT_OUT,
    name: '',
    previewBin: '',
    shellBin: '',
    brave: '',
    useGpu: process.platform !== 'linux',
    homeShot: '',
    snapshotGapSec: 3600,
    forceSnapshots: false,
    positional: [],
  };
  for (let i = 1; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--duration') opts.durationSec = Number(argv[++i]);
    else if (a === '--interval') opts.intervalSec = Number(argv[++i]);
    else if (a === '--warmup') opts.warmupMin = Number(argv[++i]);
    else if (a === '--out-dir') opts.outDir = resolve(argv[++i]);
    else if (a === '--name') opts.name = argv[++i];
    else if (a === '--preview-bin') opts.previewBin = resolve(argv[++i]);
    else if (a === '--shell-bin') opts.shellBin = resolve(argv[++i]);
    else if (a === '--brave') opts.brave = argv[++i];
    else if (a === '--gpu') opts.useGpu = true;
    else if (a === '--no-gpu') opts.useGpu = false;
    else if (a === '--home-shot') opts.homeShot = resolve(argv[++i]);
    else if (a === '--snapshot-gap') opts.snapshotGapSec = Number(argv[++i]);
    else if (a === '--force-snapshots') opts.forceSnapshots = true;
    else opts.positional.push(a);
  }
  return opts;
}

function runAnalyze(opts) {
  const csvPath = opts.positional[0];
  if (!csvPath) {
    throw new Error(
      'Usage: run.mjs analyze <csvPath> [--out-dir <dir>] [--name <prefix>] [--warmup <min>]',
    );
  }
  const lines = readFileSync(csvPath, 'utf8').trim().split('\n');
  const cols = lines[0].split(',');
  const rows = lines.slice(1).map((line) => {
    const vals = line.split(',');
    const obj = {};
    cols.forEach((c, idx) => {
      const raw = vals[idx] ?? '';
      obj[c] = STRING_COLS.has(c) ? raw : Number(raw);
    });
    return obj;
  });
  const prefix = opts.name || 'analyzed';
  mkdirSync(opts.outDir, { recursive: true });
  const isActive = cols.includes('js_heap_used_mib');
  const { metrics, rssMetrics, charts } = isActive
    ? renderActiveCharts(rows, opts.outDir, prefix, opts.warmupMin)
    : renderShellCharts(
        rows.filter((r) => r.phase !== 'pre_hide'),
        opts.outDir,
        prefix,
        opts.warmupMin,
      );
  const summary = formatSummary(prefix, metrics, rssMetrics, { csv: csvPath, charts: charts.length });
  console.log(summary.text);
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  if (opts.mode === 'active') await runActive(opts);
  else if (opts.mode === 'tray' || opts.mode === 'idle') await runShellMode(opts);
  else if (opts.mode === 'analyze') runAnalyze(opts);
  else if (opts.mode === 'diff-heaps') {
    const [a, b] = opts.positional;
    if (!a || !b) throw new Error('Usage: run.mjs diff-heaps <a.heapsnapshot> <b.heapsnapshot>');
    console.log(diffHeapSnapshots(a, b).text);
  } else {
    console.error(
      'Usage: node scripts/soak/run.mjs <active|tray|idle|analyze|diff-heaps> [--duration <sec>] [--interval <sec>] [--warmup <min>] [--out-dir <dir>] [--name <prefix>] [--preview-bin <path>] [--shell-bin <path>] [--brave <path>]',
    );
    process.exit(1);
  }
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
