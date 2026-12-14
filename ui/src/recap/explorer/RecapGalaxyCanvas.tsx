import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useSlice } from '../../core';
import type { RecapData, RecapGalaxyPoint } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { navigate } from '../../router';
import {
  Chip,
  formatCount,
  imageProxyUrl,
  Meter,
  MusicNoteIcon,
  PlayIcon,
  RotateCcwIcon,
  SafeImg,
} from '../../ui';
import { CLUSTER_HEX } from '../palettes';
import { RecapTrackChip } from '../RecapTrackChip';
import { axisLabelKey, clusterLabelKey, formatMonthLong } from '../types';
import type { PreviewTarget } from '../useRecapAudio';

type ViewTransform = { scale: number; ox: number; oy: number };

export const RecapGalaxyTab = memo(function RecapGalaxyTab({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const lang = useLang();
  const { sonic } = data;
  const [clusterFilter, setClusterFilter] = useState<number | null>(null);
  const [hovered, setHovered] = useState<RecapGalaxyPoint | null>(null);
  const [tipPos, setTipPos] = useState<{ x: number; y: number }>({ x: 0, y: 0 });
  const playingUrn = useSlice('player.preview', (p) =>
    p?.kind === 'moment' && p.phase === 'playing' ? p.urn : null,
  );

  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const wrapRef = useRef<HTMLDivElement | null>(null);
  const transformRef = useRef<ViewTransform>({ scale: 1, ox: 0, oy: 0 });
  const dragRef = useRef<{
    active: boolean;
    sx: number;
    sy: number;
    ox: number;
    oy: number;
    moved: boolean;
  }>({
    active: false,
    sx: 0,
    sy: 0,
    ox: 0,
    oy: 0,
    moved: false,
  });
  const hoveredUrnRef = useRef<string | null>(null);
  const sizeRef = useRef<{ w: number; h: number }>({ w: 640, h: 480 });

  const clusterColor = useMemo(() => {
    const map = new Map<number, string>();
    for (const c of sonic.clusters) {
      map.set(c.id, c.colorHex || CLUSTER_HEX[c.id % CLUSTER_HEX.length] || '#ff5500');
    }
    return (id: number): string => map.get(id) ?? CLUSTER_HEX[id % CLUSTER_HEX.length] ?? '#ff5500';
  }, [sonic.clusters]);

  const points = useMemo(
    () =>
      clusterFilter === null
        ? sonic.galaxy
        : sonic.galaxy.filter((p) => p.clusterId === clusterFilter),
    [clusterFilter, sonic.galaxy],
  );

  const worldToScreen = useCallback((x: number, y: number) => {
    const { w, h } = sizeRef.current;
    const { scale, ox, oy } = transformRef.current;
    const pad = Math.min(w, h) * 0.41;
    return {
      sx: w * 0.5 + ox + x * pad * scale,
      sy: h * 0.5 + oy - y * pad * scale,
    };
  }, []);

  const draw = useCallback(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const dpr = Math.min(2, window.devicePixelRatio || 1);
    const { w, h } = sizeRef.current;
    if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
      canvas.width = Math.max(1, Math.round(w * dpr));
      canvas.height = Math.max(1, Math.round(h * dpr));
    }

    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);

    const isLight = document.documentElement.dataset.scheme === 'white';
    const gridStroke = isLight ? 'rgba(18, 18, 22, 0.08)' : 'rgba(255, 255, 255, 0.08)';
    const textMuted = isLight ? 'rgba(18, 18, 22, 0.42)' : 'rgba(255, 255, 255, 0.42)';

    const center = worldToScreen(0, 0);
    const unitR = Math.min(w, h) * 0.41 * transformRef.current.scale;

    ctx.strokeStyle = gridStroke;
    ctx.lineWidth = 1;
    for (const rMul of [0.35, 0.68, 1.0]) {
      ctx.beginPath();
      ctx.arc(center.sx, center.sy, unitR * rMul, 0, Math.PI * 2);
      ctx.stroke();
    }
    ctx.beginPath();
    ctx.moveTo(center.sx - unitR * 1.08, center.sy);
    ctx.lineTo(center.sx + unitR * 1.08, center.sy);
    ctx.moveTo(center.sx, center.sy - unitR * 1.08);
    ctx.lineTo(center.sx, center.sy + unitR * 1.08);
    ctx.stroke();

    const groups = new Map<number, { sx: number; sy: number; count: number }>();
    for (const pt of points) {
      const p = worldToScreen(pt.x, pt.y);
      const acc = groups.get(pt.clusterId) ?? { sx: 0, sy: 0, count: 0 };
      acc.sx += p.sx;
      acc.sy += p.sy;
      acc.count += 1;
      groups.set(pt.clusterId, acc);
    }

    for (const [cid, acc] of groups) {
      const cx = acc.sx / acc.count;
      const cy = acc.sy / acc.count;
      const color = clusterColor(cid);
      const grad = ctx.createRadialGradient(cx, cy, 4, cx, cy, Math.max(70, unitR * 0.48));
      grad.addColorStop(0, `${color}30`);
      grad.addColorStop(1, `${color}00`);
      ctx.fillStyle = grad;
      ctx.beginPath();
      ctx.arc(cx, cy, Math.max(70, unitR * 0.48), 0, Math.PI * 2);
      ctx.fill();
    }

    const maxPlays = Math.max(1, ...points.map((p) => p.plays));
    const ordered = [...points].sort((a, b) => {
      const aPri = hoveredUrnRef.current === a.urn || playingUrn === a.urn ? 1 : 0;
      const bPri = hoveredUrnRef.current === b.urn || playingUrn === b.urn ? 1 : 0;
      if (aPri !== bPri) return bPri - aPri;
      return b.plays - a.plays;
    });

    const projected = ordered.map((pt) => {
      const p = worldToScreen(pt.x, pt.y);
      const weight = Math.sqrt(pt.plays / maxPlays);
      const baseR = 4.2 + weight * 8.5;
      const isHover = hoveredUrnRef.current === pt.urn;
      const isPlay = playingUrn === pt.urn;
      const color = clusterColor(pt.clusterId);
      return { pt, p, weight, baseR, isHover, isPlay, color };
    });

    for (const item of projected) {
      const { p, baseR, isHover, isPlay, color } = item;
      if (p.sx < -24 || p.sx > w + 24 || p.sy < -24 || p.sy > h + 24) continue;
      if (isHover || isPlay) {
        ctx.beginPath();
        ctx.arc(p.sx, p.sy, baseR + 7, 0, Math.PI * 2);
        ctx.strokeStyle = isPlay ? (isLight ? '#111111' : '#ffffff') : color;
        ctx.lineWidth = 1.8;
        ctx.stroke();
      }

      ctx.beginPath();
      ctx.arc(p.sx, p.sy, isHover ? baseR + 2 : baseR, 0, Math.PI * 2);
      ctx.fillStyle = color;
      ctx.globalAlpha = isHover || isPlay ? 1 : 0.84;
      ctx.fill();
      ctx.globalAlpha = 1;
    }

    const placed: Array<{ x: number; y: number; w: number; h: number }> = [];
    const fontFamily = getComputedStyle(canvas).fontFamily || 'system-ui, sans-serif';
    ctx.font = `500 11px ${fontFamily}`;
    for (const item of projected) {
      const { pt, p, weight, baseR, isHover, isPlay } = item;
      if (p.sx < -24 || p.sx > w + 24 || p.sy < -24 || p.sy > h + 24) continue;
      if (!(weight > 0.62 || isHover || isPlay)) continue;
      const label = pt.title.slice(0, 22);
      const lw = ctx.measureText(label).width;
      const lx = p.sx + baseR + 6;
      const ly = p.sy - 8;
      const lh = 15;
      if (lx + lw > w - 8) continue;
      const collides =
        !isHover &&
        !isPlay &&
        placed.some(
          (b) => lx < b.x + b.w + 6 && lx + lw + 6 > b.x && ly < b.y + b.h + 3 && ly + lh + 3 > b.y,
        );
      if (collides) continue;
      placed.push({ x: lx, y: ly, w: lw, h: lh });
      ctx.fillStyle = isHover || isPlay ? (isLight ? '#111' : '#fff') : textMuted;
      ctx.fillText(label, lx, p.sy + 4);
    }
  }, [clusterColor, playingUrn, points, worldToScreen]);

  useEffect(() => {
    const wrap = wrapRef.current;
    if (!wrap) return;
    const ro = new ResizeObserver(([entry]) => {
      if (!entry) return;
      sizeRef.current = {
        w: Math.max(200, Math.floor(entry.contentRect.width)),
        h: Math.max(260, Math.floor(entry.contentRect.height)),
      };
      draw();
    });
    ro.observe(wrap);
    return () => ro.disconnect();
  }, [draw]);

  useEffect(() => {
    draw();
  }, [draw]);

  useEffect(() => {
    const mo = new MutationObserver(() => draw());
    mo.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ['data-scheme'],
    });
    return () => mo.disconnect();
  }, [draw]);

  const hitTest = useCallback(
    (clientX: number, clientY: number) => {
      const canvas = canvasRef.current;
      if (!canvas) return null;
      const rect = canvas.getBoundingClientRect();
      const mx = clientX - rect.left;
      const my = clientY - rect.top;
      let best: { pt: RecapGalaxyPoint; dist: number } | null = null;
      for (const pt of points) {
        const p = worldToScreen(pt.x, pt.y);
        const dist = Math.hypot(p.sx - mx, p.sy - my);
        if (dist <= 18 && (!best || dist < best.dist)) {
          best = { pt, dist };
        }
      }
      return { pt: best?.pt ?? null, mx, my };
    },
    [points, worldToScreen],
  );

  const resetView = useCallback(() => {
    transformRef.current = { scale: 1, ox: 0, oy: 0 };
    draw();
  }, [draw]);

  return (
    <div className="rc-galaxy-layout" data-ui="recap-galaxy-tab">
      <div className="rc-galaxy-stage" ref={wrapRef}>
        <div className="rc-galaxy-bar">
          <div className="rc-galaxy-chips">
            <Chip
              label={t('recapGalaxyAll')}
              active={clusterFilter === null}
              onClick={() => setClusterFilter(null)}
            />
            {sonic.clusters.map((c) => (
              <Chip
                key={c.id}
                active={clusterFilter === c.id}
                icon={
                  <span
                    className="rc-dot-swatch"
                    style={{
                      background: c.colorHex || CLUSTER_HEX[c.id % CLUSTER_HEX.length] || '#ff5500',
                    }}
                  />
                }
                label={`${c.topGenre || t(clusterLabelKey(c.id))} · ${c.sharePct}%`}
                onClick={() => setClusterFilter(clusterFilter === c.id ? null : c.id)}
              />
            ))}
          </div>
          <button type="button" className="rc-galaxy-reset" onClick={resetView}>
            <RotateCcwIcon size={13} />
            <span>{t('recapGalaxyReset')}</span>
          </button>
        </div>

        {sonic.galaxy.length === 0 ? (
          <div className="rc-galaxy-empty">{t('recapGalaxyEmpty')}</div>
        ) : (
          <canvas
            ref={canvasRef}
            className="rc-galaxy-canvas"
            onPointerDown={(e) => {
              dragRef.current = {
                active: true,
                sx: e.clientX,
                sy: e.clientY,
                ox: transformRef.current.ox,
                oy: transformRef.current.oy,
                moved: false,
              };
            }}
            onPointerMove={(e) => {
              if (dragRef.current.active) {
                const dx = e.clientX - dragRef.current.sx;
                const dy = e.clientY - dragRef.current.sy;
                if (Math.hypot(dx, dy) > 4) dragRef.current.moved = true;
                transformRef.current.ox = dragRef.current.ox + dx;
                transformRef.current.oy = dragRef.current.oy + dy;
                draw();
                return;
              }
              const hit = hitTest(e.clientX, e.clientY);
              if (!hit) return;
              const nextUrn = hit.pt?.urn ?? null;
              if (nextUrn !== hoveredUrnRef.current) {
                hoveredUrnRef.current = nextUrn;
                setHovered(hit.pt);
                draw();
              }
              if (hit.pt) {
                setTipPos({ x: hit.mx, y: hit.my });
              }
            }}
            onPointerUp={(e) => {
              const wasMoved = dragRef.current.moved;
              dragRef.current.active = false;
              if (wasMoved) return;
              const hit = hitTest(e.clientX, e.clientY);
              if (hit?.pt) {
                onPreview({
                  urn: hit.pt.urn,
                  title: hit.pt.title,
                  artistName: hit.pt.artistName,
                  artworkUrl: hit.pt.artworkUrl ?? null,
                  startMs: hit.pt.highlight?.startMs ?? 0,
                  lengthMs: hit.pt.highlight?.lengthMs ?? 20_000,
                });
              }
            }}
            onDoubleClick={(e) => {
              const hit = hitTest(e.clientX, e.clientY);
              if (hit?.pt) navigate(`/track/${encodeURIComponent(hit.pt.urn)}`);
            }}
            onPointerLeave={() => {
              dragRef.current.active = false;
              if (hoveredUrnRef.current !== null) {
                hoveredUrnRef.current = null;
                setHovered(null);
                draw();
              }
            }}
            onWheel={(e) => {
              e.preventDefault();
              const factor = e.deltaY < 0 ? 1.14 : 0.88;
              transformRef.current.scale = Math.max(
                0.65,
                Math.min(3.4, transformRef.current.scale * factor),
              );
              draw();
            }}
          />
        )}

        {hovered && (
          <div
            className="rc-galaxy-tip"
            style={{
              left: Math.min(sizeRef.current.w - 230, Math.max(12, tipPos.x + 16)),
              top: Math.min(sizeRef.current.h - 86, Math.max(54, tipPos.y - 20)),
            }}
          >
            <div className="rc-galaxy-tip__art">
              {(() => {
                const art = imageProxyUrl(hovered.artworkUrl ?? null, 't200x200');
                return art ? <SafeImg src={art} alt="" /> : <MusicNoteIcon size={14} />;
              })()}
            </div>
            <div className="rc-galaxy-tip__copy">
              <div className="rc-galaxy-tip__title">{hovered.title}</div>
              <div className="rc-galaxy-tip__sub">
                {hovered.artistName} ·{' '}
                {t('recapPlaysCount', { formatted: formatCount(hovered.plays) })}
              </div>
            </div>
            <PlayIcon size={13} />
          </div>
        )}

        <div className="rc-galaxy-hint">{t('recapGalaxyHint')}</div>
      </div>

      <aside className="rc-galaxy-side">
        <div className="rc-panel">
          <div className="rc-panel__head">
            <span>{t('recapSonicDnaEyebrow')}</span>
            <span className="rc-mono-num">
              {t('recapSonicDiversity', { score: sonic.diversityScore })}
            </span>
          </div>
          <div className="rc-axes">
            {sonic.axes.map((axis) => (
              <div key={axis.id} className="rc-axis-row">
                <div className="rc-axis-row__head">
                  <span>{t(axisLabelKey(axis.id))}</span>
                  <span className="rc-mono-num">{axis.value}</span>
                </div>
                <Meter value={axis.value / 100} size="sm" />
              </div>
            ))}
          </div>
        </div>

        {sonic.pivotMonth && (
          <div className="rc-panel">
            <div className="rc-panel__head">
              <span>{t('recapErasEyebrow')}</span>
              <span className="rc-mono-num">{sonic.pivotMonth.shiftPct}%</span>
            </div>
            <p className="rc-panel__desc">
              {t('recapEraPivot', {
                from: formatMonthLong(lang, sonic.pivotMonth.fromMonth),
                to: formatMonthLong(lang, sonic.pivotMonth.month),
                pct: sonic.pivotMonth.shiftPct,
              })}
            </p>
            <div className="rc-stack-sm">
              {sonic.pivotMonth.beforeTrack && (
                <RecapTrackChip
                  urn={sonic.pivotMonth.beforeTrack.urn}
                  title={sonic.pivotMonth.beforeTrack.title}
                  artistName={sonic.pivotMonth.beforeTrack.artistName}
                  artworkUrl={sonic.pivotMonth.beforeTrack.artworkUrl}
                  durationMs={sonic.pivotMonth.beforeTrack.durationMs}
                  highlight={sonic.pivotMonth.beforeTrack.highlight}
                  onPreview={onPreview}
                  compact
                />
              )}
              {sonic.pivotMonth.afterTrack && (
                <RecapTrackChip
                  urn={sonic.pivotMonth.afterTrack.urn}
                  title={sonic.pivotMonth.afterTrack.title}
                  artistName={sonic.pivotMonth.afterTrack.artistName}
                  artworkUrl={sonic.pivotMonth.afterTrack.artworkUrl}
                  durationMs={sonic.pivotMonth.afterTrack.durationMs}
                  highlight={sonic.pivotMonth.afterTrack.highlight}
                  onPreview={onPreview}
                  compact
                />
              )}
            </div>
          </div>
        )}

        {sonic.opposites && (
          <div className="rc-panel">
            <div className="rc-panel__head">
              <span>{t('recapSonicOpposites')}</span>
              <span className="rc-mono-num">
                {t('recapSonicDistance', { pct: sonic.opposites.distancePct })}
              </span>
            </div>
            <div className="rc-stack-sm">
              <RecapTrackChip
                urn={sonic.opposites.trackA.urn}
                title={sonic.opposites.trackA.title}
                artistName={sonic.opposites.trackA.artistName}
                artworkUrl={sonic.opposites.trackA.artworkUrl}
                durationMs={sonic.opposites.trackA.durationMs}
                highlight={sonic.opposites.trackA.highlight}
                onPreview={onPreview}
                compact
              />
              <RecapTrackChip
                urn={sonic.opposites.trackB.urn}
                title={sonic.opposites.trackB.title}
                artistName={sonic.opposites.trackB.artistName}
                artworkUrl={sonic.opposites.trackB.artworkUrl}
                durationMs={sonic.opposites.trackB.durationMs}
                highlight={sonic.opposites.trackB.highlight}
                onPreview={onPreview}
                compact
              />
            </div>
          </div>
        )}
      </aside>
    </div>
  );
});
