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
import { RecapTrackChip } from '../RecapTrackChip';
import { axisLabelKey, clusterLabelKey, formatMonthLong } from '../types';
import type { PreviewTarget } from '../useRecapAudio';
import {
  buildClusterColorLookup,
  type CanvasSize,
  clampTooltipPos,
  clampZoomScale,
  DEFAULT_TRANSFORM,
  type DragState,
  hitTestPoint,
  toPreviewTarget,
  type ViewTransform,
} from './galaxyMath';
import { drawGalaxyCanvas } from './galaxyRenderer';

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
  const transformRef = useRef<ViewTransform>({ ...DEFAULT_TRANSFORM });
  const dragRef = useRef<DragState>({ active: false, sx: 0, sy: 0, ox: 0, oy: 0, moved: false });
  const hoveredUrnRef = useRef<string | null>(null);
  const sizeRef = useRef<CanvasSize>({ w: 640, h: 480 });

  const clusterColor = useMemo(() => buildClusterColorLookup(sonic.clusters), [sonic.clusters]);
  const points = useMemo(
    () =>
      clusterFilter === null
        ? sonic.galaxy
        : sonic.galaxy.filter((p) => p.cluster_id === clusterFilter),
    [clusterFilter, sonic.galaxy],
  );

  const draw = useCallback(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    drawGalaxyCanvas({
      canvas,
      size: sizeRef.current,
      transform: transformRef.current,
      points,
      hoveredUrn: hoveredUrnRef.current,
      playingUrn,
      clusterColor,
    });
  }, [clusterColor, playingUrn, points]);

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
    mo.observe(document.documentElement, { attributes: true, attributeFilter: ['data-scheme'] });
    return () => mo.disconnect();
  }, [draw]);

  const hitTest = useCallback(
    (clientX: number, clientY: number) => {
      const canvas = canvasRef.current;
      if (!canvas) return null;
      const rect = canvas.getBoundingClientRect();
      const mx = clientX - rect.left;
      const my = clientY - rect.top;
      return { pt: hitTestPoint(points, mx, my, sizeRef.current, transformRef.current), mx, my };
    },
    [points],
  );

  const resetView = useCallback(() => {
    transformRef.current = { ...DEFAULT_TRANSFORM };
    draw();
  }, [draw]);

  const hoveredArt = hovered ? imageProxyUrl(hovered.artwork_url ?? null, 't200x200') : null;
  const pivotTracks = [sonic.pivot_month?.before_track, sonic.pivot_month?.after_track].filter(
    (tr): tr is NonNullable<typeof tr> => Boolean(tr),
  );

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
                icon={<span className="rc-dot-swatch" style={{ background: clusterColor(c.id) }} />}
                label={`${c.top_genre || t(clusterLabelKey(c.id))} · ${c.share_pct}%`}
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
              if (hit.pt) setTipPos({ x: hit.mx, y: hit.my });
            }}
            onPointerUp={(e) => {
              const wasMoved = dragRef.current.moved;
              dragRef.current.active = false;
              if (wasMoved) return;
              const hit = hitTest(e.clientX, e.clientY);
              if (hit?.pt) onPreview(toPreviewTarget(hit.pt));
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
              transformRef.current.scale = clampZoomScale(transformRef.current.scale, e.deltaY);
              draw();
            }}
          />
        )}

        {hovered && (
          <div className="rc-galaxy-tip" style={clampTooltipPos(tipPos, sizeRef.current)}>
            <div className="rc-galaxy-tip__art">
              {hoveredArt ? <SafeImg src={hoveredArt} alt="" /> : <MusicNoteIcon size={14} />}
            </div>
            <div className="rc-galaxy-tip__copy">
              <div className="rc-galaxy-tip__title">{hovered.title}</div>
              <div className="rc-galaxy-tip__sub">
                {hovered.artist_name} ·{' '}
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
              {t('recapSonicDiversity', { score: sonic.diversity_score })}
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

        {sonic.pivot_month && (
          <div className="rc-panel">
            <div className="rc-panel__head">
              <span>{t('recapErasEyebrow')}</span>
              <span className="rc-mono-num">{sonic.pivot_month.shift_pct}%</span>
            </div>
            <p className="rc-panel__desc">
              {t('recapEraPivot', {
                from: formatMonthLong(lang, sonic.pivot_month.from_month),
                to: formatMonthLong(lang, sonic.pivot_month.month),
                pct: sonic.pivot_month.shift_pct,
              })}
            </p>
            <div className="rc-stack-sm">
              {pivotTracks.map((tr) => (
                <RecapTrackChip
                  key={tr.urn}
                  urn={tr.urn}
                  title={tr.title}
                  artistName={tr.artist_name}
                  artworkUrl={tr.artwork_url}
                  durationMs={tr.duration_ms}
                  highlight={tr.highlight}
                  onPreview={onPreview}
                  compact
                />
              ))}
            </div>
          </div>
        )}

        {sonic.opposites && (
          <div className="rc-panel">
            <div className="rc-panel__head">
              <span>{t('recapSonicOpposites')}</span>
              <span className="rc-mono-num">
                {t('recapSonicDistance', { pct: sonic.opposites.distance_pct })}
              </span>
            </div>
            <div className="rc-stack-sm">
              {[sonic.opposites.track_a, sonic.opposites.track_b].map((tr) => (
                <RecapTrackChip
                  key={tr.urn}
                  urn={tr.urn}
                  title={tr.title}
                  artistName={tr.artist_name}
                  artworkUrl={tr.artwork_url}
                  durationMs={tr.duration_ms}
                  highlight={tr.highlight}
                  onPreview={onPreview}
                  compact
                />
              ))}
            </div>
          </div>
        )}
      </aside>
    </div>
  );
});
