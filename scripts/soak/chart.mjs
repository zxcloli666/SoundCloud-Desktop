import { Canvas } from './png.mjs';

const PALETTE = [
  [37, 99, 235],
  [220, 38, 38],
  [5, 150, 105],
  [217, 119, 6],
  [124, 58, 237],
  [15, 118, 110],
  [107, 114, 128],
];

const BG = [255, 255, 255];
const GRID = [229, 231, 235];
const AXIS = [107, 114, 128];
const INK = [17, 24, 39];
const MUTED = [75, 85, 99];
const WARM_SHADE = [254, 243, 199];
const TREND = [156, 163, 175];

function metricLabel(kind) {
  if (kind === 'pss') return 'PSS';
  if (kind === 'private_bytes') return 'PRIVATE BYTES';
  return 'PHYS FOOTPRINT';
}

export function analyzeSeries(points, warmupMin, flatLimits) {
  if (points.length === 0) {
    return { start: 0, warm: 0, end: 0, minVal: 0, maxVal: 0, slopePerHour: 0, effectiveWarmupMin: warmupMin, verdict: 'FLAT' };
  }
  const maxMin = points[points.length - 1].min;
  const effectiveWarmupMin = maxMin > warmupMin + 1 ? warmupMin : Math.max(0, maxMin / 3);
  const start = points[0].value;
  const post = points.filter((p) => p.min >= effectiveWarmupMin - 1e-6);
  const use = post.length >= 2 ? post : points;
  const warm = use[0].value;
  const end = use[use.length - 1].value;

  let minVal = Infinity;
  let maxVal = -Infinity;
  let sumX = 0;
  let sumY = 0;
  for (const p of use) {
    if (p.value < minVal) minVal = p.value;
    if (p.value > maxVal) maxVal = p.value;
    sumX += p.min;
    sumY += p.value;
  }
  const meanX = sumX / use.length;
  const meanY = sumY / use.length;
  let num = 0;
  let den = 0;
  for (const p of use) {
    const dx = p.min - meanX;
    num += dx * (p.value - meanY);
    den += dx * dx;
  }
  const slopePerHour = (den > 1e-9 ? num / den : 0) * 60;
  const drift = end - warm;
  const growing = slopePerHour > (flatLimits?.slopePerHour ?? 2.0) && drift > (flatLimits?.drift ?? 5.0);
  return {
    start: round2(start),
    warm: round2(warm),
    end: round2(end),
    minVal: round2(minVal),
    maxVal: round2(maxVal),
    slopePerHour: round2(slopePerHour),
    effectiveWarmupMin: round2(effectiveWarmupMin),
    verdict: growing ? 'GROWING' : 'FLAT',
  };
}

function round2(v) {
  return Math.round(v * 100) / 100;
}

function fmtNum(v, decimals = 1) {
  if (Math.abs(v) >= 1000 && decimals === 0) return String(Math.round(v));
  return v.toFixed(decimals);
}

export function writeLineChartPng(outPath, spec) {
  const { title, subtitle, yUnit, series, warmupMin, decimals = 1 } = spec;
  const W = 1040;
  const H = 500;
  const left = 84;
  const right = 34;
  const top = 86;
  const bottom = 74;
  const plotW = W - left - right;
  const plotH = H - top - bottom;

  const canvas = new Canvas(W, H, BG);

  let maxX = 1;
  let minY = Infinity;
  let maxY = -Infinity;
  for (const s of series) {
    for (const p of s.points) {
      if (p.min > maxX) maxX = p.min;
      if (p.value < minY) minY = p.value;
      if (p.value > maxY) maxY = p.value;
    }
  }
  if (!Number.isFinite(minY)) {
    minY = 0;
    maxY = 1;
  }
  minY = Math.min(0, minY);
  const spanY = Math.max(maxY - minY, maxY * 0.15, 1);
  const yTop = maxY + spanY * 0.12;
  const yBottom = Math.max(0, minY);

  const mapX = (m) => left + (m / maxX) * plotW;
  const mapY = (v) => top + plotH - ((v - yBottom) / Math.max(1e-6, yTop - yBottom)) * plotH;

  const warmX = Math.min(plotW, (Math.min(warmupMin, maxX) / maxX) * plotW);
  if (warmX > 2) {
    canvas.fillRect(left, top, warmX, plotH, WARM_SHADE, 0.55);
    canvas.text(left + 6, top + 6, `WARMUP ${fmtNum(Math.min(warmupMin, maxX), 1)}M`, MUTED, 1);
  }

  for (let i = 0; i <= 5; i++) {
    const frac = i / 5;
    const py = top + plotH - frac * plotH;
    const val = yBottom + frac * (yTop - yBottom);
    canvas.line(left, py, left + plotW, py, GRID, 1);
    canvas.text(left - 8, py - 3, fmtNum(val, decimals), MUTED, 1, 'right');
  }

  for (let i = 0; i <= 6; i++) {
    const frac = i / 6;
    const px = left + frac * plotW;
    const m = frac * maxX;
    canvas.line(px, top, px, top + plotH, GRID, 1);
    canvas.text(px, top + plotH + 10, `${fmtNum(m, m < 10 ? 1 : 0)}M`, MUTED, 1, 'center');
  }

  canvas.line(left, top, left, top + plotH, AXIS, 1);
  canvas.line(left, top + plotH, left + plotW, top + plotH, AXIS, 1);

  series.forEach((s, idx) => {
    const color = s.color || PALETTE[idx % PALETTE.length];
    const pts = s.points;
    for (let i = 1; i < pts.length; i++) {
      canvas.line(
        mapX(pts[i - 1].min),
        mapY(pts[i - 1].value),
        mapX(pts[i].min),
        mapY(pts[i].value),
        color,
        2,
        Boolean(s.dashed),
      );
    }
    if (pts.length <= 45 && !s.dashed) {
      for (const p of pts) canvas.circle(mapX(p.min), mapY(p.value), 3, color);
    }
    if (series.length === 1 && s.stats && pts.length >= 2) {
      const wMin = s.stats.effectiveWarmupMin;
      const post = pts.filter((p) => p.min >= wMin - 1e-6);
      if (post.length >= 2) {
        const x0 = post[0].min;
        const x1 = post[post.length - 1].min;
        const meanX = post.reduce((a, p) => a + p.min, 0) / post.length;
        const meanY = post.reduce((a, p) => a + p.value, 0) / post.length;
        const slopeMin = s.stats.slopePerHour / 60;
        const y0 = meanY + slopeMin * (x0 - meanX);
        const y1 = meanY + slopeMin * (x1 - meanX);
        canvas.line(mapX(x0), mapY(y0), mapX(x1), mapY(y1), TREND, 2, true);
      }
    }
  });

  canvas.text(left, 18, title, INK, 2);
  if (subtitle) canvas.text(left, 44, subtitle, MUTED, 1);
  canvas.text(left, top - 16, yUnit, MUTED, 1);
  canvas.text(left + plotW / 2, H - 24, 'ELAPSED MINUTES', MUTED, 1, 'center');

  let legX = left;
  const legY = H - 46;
  series.forEach((s, idx) => {
    const color = s.color || PALETTE[idx % PALETTE.length];
    canvas.fillRect(legX, legY + 1, 14, 5, color);
    canvas.text(legX + 20, legY, s.label, INK, 1);
    legX += 20 + s.label.length * 6 + 18;
  });

  canvas.savePng(outPath);
}

export function renderActiveCharts(rows, outDir, prefix, warmupMin) {
  const kind = rows[0]?.metric_kind || 'phys_footprint';
  const label = metricLabel(kind);
  const seriesOf = (key) => rows.map((r) => ({ min: r.elapsed_s / 60, value: Number(r[key] ?? 0) }));
  const defs = [
    { key: 'host_fp_mib', rssKey: 'host_rss_mib', slug: 'host-footprint', title: `HOST ${label}`, unit: 'MIB', limits: { slopePerHour: 2, drift: 5 }, dec: 1 },
    { key: 'browser_fp_mib', rssKey: 'browser_rss_mib', slug: 'browser-footprint', title: `BRAVE BROWSER ${label}`, unit: 'MIB', limits: { slopePerHour: 3, drift: 8 }, dec: 1 },
    { key: 'renderer_fp_mib', rssKey: 'renderer_rss_mib', slug: 'renderer-footprint', title: `BRAVE RENDERER ${label}`, unit: 'MIB', limits: { slopePerHour: 3, drift: 8 }, dec: 1 },
    { key: 'gpu_fp_mib', rssKey: 'gpu_rss_mib', slug: 'gpu-footprint', title: `BRAVE GPU ${label}`, unit: 'MIB', limits: { slopePerHour: 3, drift: 8 }, dec: 1 },
    { key: 'utility_fp_mib', rssKey: 'utility_rss_mib', slug: 'utility-footprint', title: `BRAVE UTILITY ${label}`, unit: 'MIB', limits: { slopePerHour: 2, drift: 5 }, dec: 1 },
    { key: 'total_fp_mib', rssKey: 'total_rss_mib', slug: 'total-footprint', title: `TOTAL APP ${label}`, unit: 'MIB', limits: { slopePerHour: 5, drift: 12 }, dec: 1 },
    { key: 'js_heap_used_mib', slug: 'js-heap', title: 'JS HEAP USED AFTER GC', unit: 'MIB', limits: { slopePerHour: 1, drift: 2 }, dec: 2 },
    { key: 'dom_nodes', slug: 'dom-nodes', title: 'DOM NODES', unit: 'COUNT', limits: { slopePerHour: 50, drift: 100 }, dec: 0 },
    { key: 'js_listeners', slug: 'js-listeners', title: 'JS EVENT LISTENERS', unit: 'COUNT', limits: { slopePerHour: 25, drift: 50 }, dec: 0 },
  ];

  const metrics = {};
  const rssMetrics = {};
  const charts = [];
  for (const def of defs) {
    const pts = seriesOf(def.key);
    const maxVal = pts.reduce((m, p) => Math.max(m, p.value), 0);
    if ((def.key === 'gpu_fp_mib' || def.key === 'utility_fp_mib') && maxVal === 0) continue;
    const stats = analyzeSeries(pts, warmupMin, def.limits);
    metrics[def.key] = stats;
    if (def.rssKey) rssMetrics[def.rssKey] = analyzeSeries(seriesOf(def.rssKey), warmupMin, def.limits);
    const outPath = `${outDir}/${prefix}-${def.slug}.png`;
    const sub = `START ${stats.start}  WARM ${stats.warm}  END ${stats.end}  SLOPE ${stats.slopePerHour}/H  ${stats.verdict}`;
    const series =
      def.key === 'total_fp_mib'
        ? [
            { label: 'TOTAL FP', points: pts, stats },
            { label: 'HOST', points: seriesOf('host_fp_mib') },
            { label: 'RENDERER', points: seriesOf('renderer_fp_mib') },
            { label: 'BROWSER', points: seriesOf('browser_fp_mib') },
            ...(rows.some((r) => r.gpu_fp_mib > 0) ? [{ label: 'GPU', points: seriesOf('gpu_fp_mib') }] : []),
            ...(rows.some((r) => r.utility_fp_mib > 0) ? [{ label: 'UTIL', points: seriesOf('utility_fp_mib') }] : []),
            { label: 'TOTAL RSS', points: seriesOf('total_rss_mib'), dashed: true },
          ]
        : [{ label: def.title, points: pts, stats }];
    writeLineChartPng(outPath, {
      title: `${prefix.toUpperCase()} - ${def.title}`,
      subtitle: sub,
      yUnit: def.unit,
      series,
      warmupMin: stats.effectiveWarmupMin,
      decimals: def.dec,
    });
    charts.push(outPath);
  }
  return { metrics, rssMetrics, charts };
}

export function renderShellCharts(rows, outDir, prefix, warmupMin) {
  const kind = rows[0]?.metric_kind || 'phys_footprint';
  const label = metricLabel(kind);
  const seriesOf = (key) => rows.map((r) => ({ min: r.elapsed_s / 60, value: Number(r[key] ?? 0) }));
  const defs = [
    { key: 'host_fp_mib', rssKey: 'host_rss_mib', slug: 'host-footprint', title: `SHELL HOST ${label}`, unit: 'MIB', limits: { slopePerHour: 2, drift: 5 } },
    { key: 'webkit_content_fp_mib', rssKey: 'webkit_content_rss_mib', slug: 'webkit-content-footprint', title: `WEBKIT WEBCONTENT ${label}`, unit: 'MIB', limits: { slopePerHour: 2, drift: 5 } },
    { key: 'webkit_network_fp_mib', rssKey: 'webkit_network_rss_mib', slug: 'webkit-network-footprint', title: `WEBKIT NETWORKING ${label}`, unit: 'MIB', limits: { slopePerHour: 2, drift: 5 } },
    { key: 'webkit_gpu_fp_mib', rssKey: 'webkit_gpu_rss_mib', slug: 'webkit-gpu-footprint', title: `WEBKIT GPU ${label}`, unit: 'MIB', limits: { slopePerHour: 2, drift: 5 } },
    { key: 'total_fp_mib', rssKey: 'total_rss_mib', slug: 'total-footprint', title: `TOTAL SHELL ${label}`, unit: 'MIB', limits: { slopePerHour: 4, drift: 10 } },
  ];

  const metrics = {};
  const rssMetrics = {};
  const charts = [];
  for (const def of defs) {
    const pts = seriesOf(def.key);
    const maxVal = pts.reduce((m, p) => Math.max(m, p.value), 0);
    if (def.key === 'webkit_gpu_fp_mib' && maxVal === 0) continue;
    const stats = analyzeSeries(pts, warmupMin, def.limits);
    metrics[def.key] = stats;
    rssMetrics[def.rssKey] = analyzeSeries(seriesOf(def.rssKey), warmupMin, def.limits);
    const outPath = `${outDir}/${prefix}-${def.slug}.png`;
    const sub = `START ${stats.start}  WARM ${stats.warm}  END ${stats.end}  SLOPE ${stats.slopePerHour}/H  ${stats.verdict}`;
    const series =
      def.key === 'total_fp_mib'
        ? [
            { label: 'TOTAL FP', points: pts, stats },
            { label: 'HOST', points: seriesOf('host_fp_mib') },
            { label: 'WEBCONTENT', points: seriesOf('webkit_content_fp_mib') },
            { label: 'NETWORK', points: seriesOf('webkit_network_fp_mib') },
            ...(rows.some((r) => r.webkit_gpu_fp_mib > 0) ? [{ label: 'GPU', points: seriesOf('webkit_gpu_fp_mib') }] : []),
            { label: 'TOTAL RSS', points: seriesOf('total_rss_mib'), dashed: true },
          ]
        : [{ label: def.title, points: pts, stats }];
    writeLineChartPng(outPath, {
      title: `${prefix.toUpperCase()} - ${def.title}`,
      subtitle: sub,
      yUnit: def.unit,
      series,
      warmupMin: stats.effectiveWarmupMin,
      decimals: 1,
    });
    charts.push(outPath);
  }
  return { metrics, rssMetrics, charts };
}
