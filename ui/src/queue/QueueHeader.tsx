import { memo, type RefObject, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import { type MessageKey, useT } from '../i18n';
import { CloseIcon, imageProxyUrl, ListXIcon, MusicNoteIcon, PinIcon, SafeImg } from '../ui';
import { HeroProgress } from './HeroProgress';

const MINUTE = 60_000;

function formatQueueDuration(
  t: (key: MessageKey, vars?: Record<string, string | number>) => string,
  ms: number,
): string {
  const minutes = Math.max(1, Math.round(ms / MINUTE));
  if (minutes < 60) return t('qMinutes', { count: minutes });
  return t('qHoursMinutes', { hours: Math.floor(minutes / 60), minutes: minutes % 60 });
}

const QueueTitle = memo(function QueueTitle() {
  const t = useT();
  const count = useSlice('ui.queue_head', (h) => h?.upcoming_count ?? 0);
  const ms = useSlice('ui.queue_head', (h) => h?.upcoming_duration_ms ?? 0);

  return (
    <span className="q-head__title-wrap">
      <h2 className="q-head__title">{t('queue')}</h2>
      {count > 0 && (
        <span className="q-head__summary" data-ui="queue-summary">
          {t('qSummary', { count, time: formatQueueDuration(t, ms) })}
        </span>
      )}
    </span>
  );
});

const HeaderNow = memo(function HeaderNow({ onTop }: { onTop: () => void }) {
  const t = useT();
  const title = useSlice('ui.player_track', (v) => v?.title ?? '');
  const artist = useSlice('ui.player_track', (v) => v?.artist ?? '');
  const coverRaw = useSlice('ui.player_track', (v) => v?.cover_raw ?? null);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing));
  const cover = imageProxyUrl(coverRaw, 't200x200');

  if (!title) return null;

  return (
    <button type="button" aria-label={t('qNowPlaying')} onClick={onTop} className="q-head__now">
      <span className="q-head__now-art">
        <SafeImg src={cover} alt="" decoding="async" fallback={<MusicNoteIcon size={14} />} />
        <span data-scheme="dark" className="q-head__now-eq">
          <span className="q-bars" data-live={playing ? 'true' : undefined}>
            <i />
            <i />
            <i />
          </span>
        </span>
      </span>
      <span className="q-head__now-copy">
        <span className="q-head__now-name">{title}</span>
        {artist && <span className="q-head__now-artist">{artist}</span>}
      </span>
    </button>
  );
});

export const QueueHeader = memo(function QueueHeader({
  empty,
  scrollRef,
  sentinelRef,
  onClose,
  onTop,
}: {
  empty: boolean;
  scrollRef: RefObject<HTMLDivElement | null>;
  sentinelRef: RefObject<HTMLDivElement | null>;
  onClose: () => void;
  onTop: () => void;
}) {
  const t = useT();
  const hasTracks = useSlice('ui.queue_head', (h) => h?.has_tracks ?? false);
  const pinned = useSlice('settings.desktop', (s) => s?.queue_panel_pinned ?? false);
  const [gone, setGone] = useState(false);

  useEffect(() => {
    const root = scrollRef.current;
    const node = sentinelRef.current;
    if (empty || !root || !node) {
      setGone(false);
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        const entry = entries[0];
        if (entry) setGone(!entry.isIntersecting);
      },
      { root, threshold: 0 },
    );
    observer.observe(node);
    return () => observer.disconnect();
  }, [empty, scrollRef, sentinelRef]);

  const compact = gone && !empty;

  return (
    <header className="q-head">
      <div className="q-head__slot">
        <div
          className={compact ? 'q-head__layer is-out-up' : 'q-head__layer'}
          aria-hidden={compact || undefined}
        >
          <QueueTitle />
        </div>
        <div
          className={
            compact
              ? 'q-head__layer q-head__layer--now'
              : 'q-head__layer q-head__layer--now is-out-down'
          }
          aria-hidden={!compact || undefined}
        >
          {compact && <HeaderNow onTop={onTop} />}
        </div>
      </div>

      <button
        type="button"
        data-ui="queue-pin"
        aria-pressed={pinned}
        aria-label={t('stQueuePanelPinned')}
        title={t('stQueuePanelPinned')}
        onClick={() =>
          void rpc('settings.desktop_patch', { queue_panel_pinned: !pinned }).catch(() => {})
        }
        className={pinned ? 'q-icon-btn is-active' : 'q-icon-btn'}
      >
        <PinIcon size={15} />
      </button>

      <button
        type="button"
        data-ui="queue-clear"
        disabled={!hasTracks}
        aria-label={t('qClearQueue')}
        title={t('qClearQueue')}
        onClick={() => void rpc('ui.queue_clear').catch(() => {})}
        className="q-icon-btn"
      >
        <ListXIcon size={16} />
      </button>

      <button
        type="button"
        data-ui="queue-close"
        aria-label={t('close')}
        title={t('close')}
        onClick={onClose}
        className="q-icon-btn"
      >
        <CloseIcon size={15} />
      </button>

      <div className={compact ? 'q-head__bar is-shown' : 'q-head__bar'}>
        <HeroProgress thin />
      </div>
    </header>
  );
});
