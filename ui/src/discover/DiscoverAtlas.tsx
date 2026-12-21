import { type CSSProperties, memo, useCallback, useEffect, useRef } from 'react';
import { isPageVisible, rpc, subscribeVisibility, useSlice } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import { CompassIcon, Empty, formatCount, PlayIcon, Skeleton } from '../ui';
import { AtlasOrb, DiceIcon } from './DiscoverAtlasOrb';
import './DiscoverAtlas.css';
import './DiscoverAtlasMap.css';

export const DiscoverAtlas = memo(function DiscoverAtlas() {
  const t = useT();
  const data = useSlice('ui.discover_atlas', (v) => v);
  const refs = useRef<(HTMLButtonElement | null)[]>([]);
  const fieldRef = useRef<HTMLDivElement | null>(null);
  const lastBoxRef = useRef<{ w: number; h: number }>({ w: 0, h: 0 });

  const hasError = Boolean(data?.error && (data?.nodes?.length ?? 0) === 0);

  useEffect(() => {
    if (hasError) return;
    const el = fieldRef.current;
    if (!el || typeof ResizeObserver === 'undefined') return;
    const report = (wRaw: number, hRaw: number) => {
      if (!isPageVisible()) return;
      const w = Math.round(wRaw);
      const h = Math.round(hRaw);
      if (w < 200 || h < 160) return;
      const prev = lastBoxRef.current;
      if (Math.abs(w - prev.w) < 8 && Math.abs(h - prev.h) < 8) return;
      lastBoxRef.current = { w, h };
      void rpc('ui.discover_set_atlas_box', { width: w, height: h }).catch(() => {});
    };
    const measure = () => {
      const rect = el.getBoundingClientRect();
      report(rect.width, rect.height);
    };
    measure();
    const ro = new ResizeObserver((entries) => {
      const box = entries[0]?.contentRect;
      if (box) report(box.width, box.height);
    });
    ro.observe(el);
    const unsubVis = subscribeVisibility((visible) => {
      if (visible) measure();
    });
    return () => {
      unsubVis();
      ro.disconnect();
    };
  }, [hasError]);

  const onSelect = useCallback((genre: string) => {
    void rpc('ui.discover_select_genre', { genre }).catch(() => {});
  }, []);

  const onRoll = useCallback(async () => {
    try {
      const route = await rpc('ui.discover_surprise');
      if (route) navigate(route);
    } catch {}
  }, []);

  const onWave = useCallback(() => {
    void rpc('ui.discover_play_wave').catch(() => {});
  }, []);

  const nodes = data?.nodes ?? [];
  const activeKey = data?.active_genre ?? nodes[0]?.key ?? '';

  const onOrbKey = useCallback(
    (e: React.KeyboardEvent, idx: number) => {
      const len = nodes.length;
      if (len === 0) return;
      const next =
        e.key === 'ArrowRight' || e.key === 'ArrowDown'
          ? (idx + 1) % len
          : e.key === 'ArrowLeft' || e.key === 'ArrowUp'
            ? (idx - 1 + len) % len
            : e.key === 'Home'
              ? 0
              : e.key === 'End'
                ? len - 1
                : -1;
      if (next < 0) return;
      e.preventDefault();
      const target = nodes[next];
      if (target) {
        onSelect(target.key);
        refs.current[next]?.focus();
      }
    },
    [nodes, onSelect],
  );

  const summaryParts = [
    data?.artists_count != null
      ? t('discMetaArtists', { count: formatCount(data.artists_count) })
      : '',
    data?.albums_count != null
      ? t('discMetaAlbums', { count: formatCount(data.albums_count) })
      : '',
    data?.fresh_count != null ? t('discMetaFresh', { count: formatCount(data.fresh_count) }) : '',
  ].filter(Boolean);

  const fieldStyle = {
    '--orb-x': `${data?.active_x ?? 50}%`,
    '--orb-y': `${data?.active_y ?? 40}%`,
    '--orb-col': data?.active_color ?? '#5eead4',
  } as CSSProperties;

  return (
    <div data-ui="discover-hero" className="at-map-card">
      <div className="at-map-head">
        <h1 className="at-title">{t('discAtlasTitle')}</h1>

        <div className="at-head-acts">
          <button
            type="button"
            data-ui="button"
            className="at-btn-roll"
            disabled={Boolean(data?.surprising)}
            onClick={() => void onRoll()}
          >
            <DiceIcon />
            <span>{t('discRoll')}</span>
          </button>
          <button
            type="button"
            data-ui="button"
            className="at-btn-wave"
            disabled={!data?.can_play_wave || !data?.logged_in}
            onClick={onWave}
          >
            <PlayIcon size={11} />
            <span>{t('discWave')}</span>
          </button>
        </div>

        {data?.summary_loading ? (
          <div className="at-summary">
            <Skeleton width={172} height={12} radius={999} />
          </div>
        ) : (
          summaryParts.length > 0 && (
            <div className="at-summary">
              {summaryParts.map((part, i) => (
                <span key={part} className="at-stat">
                  {i > 0 && (
                    <span className="at-stat-sep" aria-hidden="true">
                      ·
                    </span>
                  )}
                  <span>{part}</span>
                </span>
              ))}
            </div>
          )
        )}
      </div>

      {hasError ? (
        <div className="at-field at-field--empty">
          <Empty
            icon={<CompassIcon size={22} />}
            title={t('homeLoadFailed')}
            actionLabel={t('retry')}
            onAction={() => void rpc('ui.discover_retry', { scope: 'atlas' }).catch(() => {})}
          />
        </div>
      ) : (
        <div
          ref={fieldRef}
          data-ui="discover-map"
          className={data?.compact ? 'at-field is-compact' : 'at-field'}
          role="radiogroup"
          aria-label={t('discAtlasMapLabel')}
          style={fieldStyle}
        >
          <svg
            className="at-grid-svg"
            viewBox="0 0 600 320"
            preserveAspectRatio="none"
            aria-hidden="true"
          >
            <line
              x1="300"
              y1="0"
              x2="300"
              y2="320"
              stroke="currentColor"
              strokeOpacity="0.07"
              strokeDasharray="3 5"
            />
            <line
              x1="0"
              y1="160"
              x2="600"
              y2="160"
              stroke="currentColor"
              strokeOpacity="0.07"
              strokeDasharray="3 5"
            />
            <circle
              cx="300"
              cy="160"
              r="76"
              fill="none"
              stroke="currentColor"
              strokeOpacity="0.055"
            />
            <circle
              cx="300"
              cy="160"
              r="142"
              fill="none"
              stroke="currentColor"
              strokeOpacity="0.045"
            />
            <circle
              cx="300"
              cy="160"
              r="218"
              fill="none"
              stroke="currentColor"
              strokeOpacity="0.035"
            />
          </svg>

          <span className="at-axis at-axis--l">{t('discAxisCalm')}</span>
          <span className="at-axis at-axis--r">{t('discAxisDrive')}</span>
          <span className="at-axis at-axis--t">{t('discAxisTaste')}</span>
          <span className="at-axis at-axis--b">{t('discAxisCatalog')}</span>

          {nodes.map((node, i) => (
            <AtlasOrb
              key={node.key}
              node={node}
              active={node.key === activeKey}
              onSelect={onSelect}
              onKeyDown={(e) => onOrbKey(e, i)}
              setRef={(el) => {
                refs.current[i] = el;
              }}
            />
          ))}
        </div>
      )}
    </div>
  );
});
