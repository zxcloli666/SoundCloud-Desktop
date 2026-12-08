const PAINT_RE =
  /native mini-player paint renders=(\d+) clock=(true|false) canvas_w=([\d.]+) canvas_h=([\d.]+) damage=(.+)$/;
const RECT_RE =
  /Some\(Rect\s*\{\s*x:\s*([\d.-]+),\s*y:\s*([\d.-]+),\s*width:\s*([\d.]+),\s*height:\s*([\d.]+)/;

export function pct(arr, p) {
  if (!arr.length) return 0;
  const sorted = [...arr].sort((a, b) => a - b);
  const idx = Math.min(sorted.length - 1, Math.max(0, Math.ceil((p / 100) * sorted.length) - 1));
  return Number(sorted[idx].toFixed(3));
}

export function mean(arr) {
  if (!arr.length) return 0;
  return Number((arr.reduce((a, b) => a + b, 0) / arr.length).toFixed(3));
}

function parseDamage(raw, cw, ch) {
  const trimmed = raw.trim();
  if (trimmed === 'None' || trimmed === '"full"') {
    return { x: 0, y: 0, w: cw, h: ch, area: Number((cw * ch).toFixed(1)), pct: 100 };
  }
  const m = trimmed.match(RECT_RE);
  if (!m) return null;
  const w = Number(m[3]);
  const h = Number(m[4]);
  const area = w * h;
  return {
    x: Number(m[1]),
    y: Number(m[2]),
    w,
    h,
    area: Number(area.toFixed(1)),
    pct: Number(((area / Math.max(1, cw * ch)) * 100).toFixed(2)),
  };
}

export function parsePaintLine(line) {
  const m = line.match(PAINT_RE);
  if (!m) return null;
  const cw = Number(m[3]);
  const ch = Number(m[4]);
  return {
    ts: Date.now(),
    renders: Number(m[1]),
    clock: m[2] === 'true',
    cw,
    ch,
    damageRaw: m[5].trim(),
    damage: parseDamage(m[5], cw, ch),
  };
}

export function computeCpuDelta(prevCpu, nowCpu, pids, rootPid, wallNs) {
  let hostDelta = 0;
  let totalDelta = 0;
  for (const pid of pids) {
    const key = String(pid);
    const cur = nowCpu[key] ?? 0;
    const prev = prevCpu[key] ?? cur;
    const delta = Math.max(0, cur - prev);
    totalDelta += delta;
    if (pid === rootPid) hostDelta += delta;
  }
  if (wallNs <= 0) return { hostPct: 0, totalPct: 0 };
  return {
    hostPct: Number(((hostDelta / wallNs) * 100).toFixed(3)),
    totalPct: Number(((totalDelta / wallNs) * 100).toFixed(3)),
  };
}

export function buildMiniPlayerSummary(args) {
  const { opts, playSec, wcMainOpen, playRows, pauseRows, playPaints, pausePaints, csvPath, summaryPath } = args;
  const clockPaints = playPaints.filter((p) => p.clock && p.damage);
  const dmgAreas = clockPaints.map((p) => p.damage.area);
  const dmgPcts = clockPaints.map((p) => p.damage.pct);
  const rendering = {
    totalPaintsPlaying: playPaints.length,
    rendersPerSec: Number((playPaints.length / Math.max(1, playSec)).toFixed(3)),
    clockPaints: clockPaints.length,
    canvasLogical: clockPaints[0] ? `${clockPaints[0].cw}x${clockPaints[0].ch}` : '332x116',
    damageAreaPx2: {
      p50: pct(dmgAreas, 50),
      p95: pct(dmgAreas, 95),
      max: dmgAreas.length ? Math.max(...dmgAreas) : 0,
    },
    damagePctOfCanvas: {
      p50: pct(dmgPcts, 50),
      p95: pct(dmgPcts, 95),
      max: dmgPcts.length ? Math.max(...dmgPcts) : 0,
    },
    sampleDamages: clockPaints.slice(0, 6).map((p) => p.damageRaw),
    pausedRenders: pausePaints.length,
  };
  return {
    mode: `native-${opts.miniMode}-${opts.miniLook}`,
    durationSec: Number(playSec.toFixed(1)),
    pauseSec: opts.pauseSec,
    samplesPlaying: playRows.length,
    samplesPaused: pauseRows.length,
    webkitContentCountMainOpenMiniOpen: wcMainOpen,
    webkitContentCountTrayHiddenMiniOpen: pct(playRows.map((r) => r.webkit_content_count), 50),
    cpuTotalPct: {
      p50: pct(playRows.map((r) => r.cpu_total_pct), 50),
      p95: pct(playRows.map((r) => r.cpu_total_pct), 95),
      mean: mean(playRows.map((r) => r.cpu_total_pct)),
    },
    cpuHostPct: {
      p50: pct(playRows.map((r) => r.cpu_host_pct), 50),
      p95: pct(playRows.map((r) => r.cpu_host_pct), 95),
      mean: mean(playRows.map((r) => r.cpu_host_pct)),
    },
    cpuPausedTotalPct: {
      p50: pct(pauseRows.map((r) => r.cpu_total_pct), 50),
      p95: pct(pauseRows.map((r) => r.cpu_total_pct), 95),
    },
    totalRssMib: {
      p50: pct(playRows.map((r) => r.total_rss_mib), 50),
      p95: pct(playRows.map((r) => r.total_rss_mib), 95),
      end: playRows[playRows.length - 1]?.total_rss_mib ?? 0,
    },
    hostRssMib: {
      p50: pct(playRows.map((r) => r.host_rss_mib), 50),
      end: playRows[playRows.length - 1]?.host_rss_mib ?? 0,
    },
    webkitRssMib: {
      p50: pct(playRows.map((r) => r.webkit_rss_mib), 50),
      end: playRows[playRows.length - 1]?.webkit_rss_mib ?? 0,
    },
    totalFpMib: {
      p50: pct(playRows.map((r) => r.total_fp_mib), 50),
      end: playRows[playRows.length - 1]?.total_fp_mib ?? 0,
    },
    rendering,
    csvPath,
    summaryPath,
  };
}
