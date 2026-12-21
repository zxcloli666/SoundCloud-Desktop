import { type KeyboardEvent, memo, useCallback, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { DiscoverChartItemView, DiscoverChartWindow } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { openTrackMenu } from '../menu';
import { navigate } from '../router';
import {
  Empty,
  formatTime,
  imageProxyUrl,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  SafeImg,
  Skeleton,
  TrackHeartButton,
  UsersIcon,
} from '../ui';
import './DiscoverCharts.css';

const WINDOWS: readonly { id: DiscoverChartWindow; label: MessageKey }[] = [
  { id: '24h', label: 'discCharts24h' },
  { id: '7d', label: 'discCharts7d' },
  { id: '30d', label: 'discCharts30d' },
];

const INITIAL_LIMIT = 10;

const ChartRow = memo(function ChartRow({
  item,
  index,
  deckPlaying,
}: {
  item: DiscoverChartItemView;
  index: number;
  deckPlaying: boolean;
}) {
  const t = useT();
  const isCurrent = item.playing;
  const isPlaying = isCurrent && deckPlaying;
  const cover = imageProxyUrl(item.cover_raw, 't200x200');

  const onPlay = useCallback(() => {
    void rpc('ui.discover_charts_play', { index }).catch(() => {});
  }, [index]);

  const onKeyDown = useCallback(
    (e: KeyboardEvent<HTMLDivElement>) => {
      if (e.target !== e.currentTarget) return;
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        onPlay();
      }
    },
    [onPlay],
  );

  const rankClass =
    item.rank === 1
      ? 'at-ch-num is-top1'
      : item.rank === 2
        ? 'at-ch-num is-top2'
        : item.rank === 3
          ? 'at-ch-num is-top3'
          : 'at-ch-num';

  let deltaText = '·';
  let deltaClass = 'at-ch-delta is-flat';
  if (item.is_new) {
    deltaText = t('discChartsNew');
    deltaClass = 'at-ch-delta is-new';
  } else if (item.rank_delta !== null && item.rank_delta > 0) {
    deltaText = `+${item.rank_delta}`;
    deltaClass = 'at-ch-delta is-up';
  } else if (item.rank_delta !== null && item.rank_delta < 0) {
    deltaText = `${item.rank_delta}`;
    deltaClass = 'at-ch-delta is-down';
  }

  return (
    <div
      role="button"
      tabIndex={0}
      data-ui="discover-chart-row"
      className={isCurrent ? 'at-ch-row is-playing' : 'at-ch-row'}
      onClick={onPlay}
      onKeyDown={onKeyDown}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.urn, surface: 'discover' })}
    >
      <div className="at-ch-rank">
        <span className={rankClass}>{item.rank}</span>
        <span className={deltaClass}>{deltaText}</span>
      </div>

      <div className="at-ch-cov">
        <SafeImg
          src={cover}
          alt=""
          decoding="async"
          loading={index >= 10 ? 'lazy' : undefined}
          className="at-ch-cov-img"
          fallback={
            <span className="at-ch-cov-fb">
              <MusicNoteIcon size={16} />
            </span>
          }
        />
        <button
          type="button"
          className="at-ch-play"
          aria-label={isPlaying ? t('pause') : t('play')}
          onClick={(e) => {
            e.stopPropagation();
            onPlay();
          }}
        >
          {isPlaying ? <PauseIcon size={14} /> : <PlayIcon size={14} />}
        </button>
      </div>

      <div className="at-ch-info">
        <div className="at-ch-track">
          <span className="at-ch-track-title">{item.title}</span>
          {item.explicit && <span className="at-ch-exp">E</span>}
        </div>
        {item.artist_route ? (
          <button
            type="button"
            data-ui="artist-name"
            className="at-ch-artist at-ch-artist--link"
            onClick={(e) => {
              e.stopPropagation();
              navigate(item.artist_route as string);
            }}
          >
            {item.artist}
          </button>
        ) : (
          <span className="at-ch-artist">{item.artist}</span>
        )}
      </div>

      <div className="at-ch-meta">
        <span className="at-ch-listeners" title={t('discChartsListeners')}>
          <UsersIcon size={11} />
          <span>{item.unique_listeners}</span>
        </span>
        <span className="at-ch-dur">{formatTime(item.duration_ms / 1000)}</span>
        <TrackHeartButton
          urn={item.urn}
          size={13}
          className="st-act-btn"
          likedClassName="is-liked"
          superClassName="is-liked is-super"
        />
      </div>
    </div>
  );
});

export const DiscoverCharts = memo(function DiscoverCharts() {
  const t = useT();
  const charts = useSlice('ui.discover_charts', (s) => s);
  const [expanded, setExpanded] = useState(false);

  const activeWindow: DiscoverChartWindow = charts?.window ?? '7d';
  const items = charts?.items ?? [];
  const loading = charts?.loading ?? true;
  const deckPlaying = charts?.playing ?? false;
  const visible = expanded ? items : items.slice(0, INITIAL_LIMIT);

  const selectWindow = useCallback((window: DiscoverChartWindow) => {
    setExpanded(false);
    void rpc('ui.discover_charts_window', { window }).catch(() => {});
  }, []);

  return (
    <section data-ui="discover-charts" className="at-charts">
      <header className="at-ch-head">
        <div className="at-ch-titles">
          <h2 className="at-ch-title">{t('discChartsTitle')}</h2>
          <span className="at-ch-sub">{t('discChartsSubtitle')}</span>
        </div>
        <div className="at-ch-tabs" role="tablist" aria-label={t('discChartsTitle')}>
          {WINDOWS.map((w) => (
            <button
              key={w.id}
              type="button"
              role="tab"
              aria-selected={activeWindow === w.id}
              className="at-st-pill"
              onClick={() => selectWindow(w.id)}
            >
              {t(w.label)}
            </button>
          ))}
        </div>
      </header>

      {loading && items.length === 0 ? (
        <div className="at-ch-grid">
          {Array.from({ length: INITIAL_LIMIT }, (_, i) => (
            <Skeleton key={`ch-sk-${i}`} className="at-ch-skel" />
          ))}
        </div>
      ) : items.length === 0 ? (
        <Empty title={t('discChartsEmpty')} />
      ) : (
        <>
          <div className="at-ch-grid">
            {visible.map((item, idx) => (
              <ChartRow
                key={`${activeWindow}:${item.urn}`}
                item={item}
                index={idx}
                deckPlaying={deckPlaying}
              />
            ))}
          </div>
          {items.length > INITIAL_LIMIT && (
            <div className="at-ch-foot">
              <button
                type="button"
                className="at-ch-more"
                onClick={() => setExpanded((prev) => !prev)}
              >
                {expanded
                  ? t('discChartsShowTop10')
                  : t('discChartsShowAll', { count: items.length })}
              </button>
            </div>
          )}
        </>
      )}
    </section>
  );
});
