import { memo, type ReactNode } from 'react';
import { rpc, useSlice } from '../core';
import type { QueueContextKind, QueueGroup } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  ChevronDownIcon,
  ClockIcon,
  DiscIcon,
  HeartIcon,
  InfinityIcon,
  ListMusicIcon,
  ListPlusIcon,
  RadioIcon,
  StarIcon,
  WaveIcon,
} from '../ui';

const CONTEXT_LABEL: Record<Exclude<QueueContextKind, 'playlist' | 'album'>, MessageKey> = {
  wave: 'qFromWave',
  artist_wave: 'qFromArtistWave',
  similar: 'qFromSimilar',
  likes: 'qFromLikes',
  superlikes: 'qFromSuperlikes',
};

function contextIcon(kind: QueueContextKind | null): ReactNode {
  switch (kind) {
    case 'wave':
    case 'artist_wave':
      return <WaveIcon size={13} />;
    case 'similar':
      return <RadioIcon size={13} />;
    case 'likes':
      return <HeartIcon size={13} />;
    case 'superlikes':
      return <StarIcon size={13} />;
    case 'album':
      return <DiscIcon size={13} />;
    default:
      return <ListMusicIcon size={13} />;
  }
}

export const PlayedToggle = memo(function PlayedToggle({
  count,
  open,
}: {
  count: number;
  open: boolean;
}) {
  const t = useT();
  return (
    <div className="q-played-wrap">
      <button
        type="button"
        data-ui="queue-played"
        aria-expanded={open}
        onClick={() => void rpc('ui.queue_toggle_played').catch(() => {})}
        className="q-played"
      >
        <ClockIcon size={13} />
        <span className="q-played__label">{t('qPlayed')}</span>
        <span className="q-played__count">{count}</span>
        <span className="q-spacer" />
        <span className={open ? 'q-played__chev is-open' : 'q-played__chev'}>
          <ChevronDownIcon size={14} />
        </span>
      </button>
    </div>
  );
});

const AutoplaySwitch = memo(function AutoplaySwitch() {
  const t = useT();
  const autoplay = useSlice('settings.core', (s) => s?.autoplay ?? true);

  return (
    <button
      type="button"
      role="switch"
      data-ui="queue-autoplay"
      aria-checked={autoplay}
      aria-label={t('qAutoplay')}
      title={autoplay ? t('qAutoplayOn') : t('qAutoplayOff')}
      onClick={() => void rpc('settings.patch', { autoplay: !autoplay }).catch(() => {})}
      className="q-switch"
    />
  );
});

const ContextLabel = memo(function ContextLabel() {
  const t = useT();
  const kind = useSlice('ui.queue_head', (h) => h?.context_kind ?? null);
  const playlistTitle = useSlice('ui.queue_head', (h) => h?.playlist_title ?? null);

  let label: string;
  if (!kind) {
    label = t('homeUpNext');
  } else if (kind === 'playlist') {
    label = playlistTitle ? t('qFromPlaylist', { name: playlistTitle }) : t('qFromPlaylistAny');
  } else if (kind === 'album') {
    label = playlistTitle ? t('qFromPlaylist', { name: playlistTitle }) : t('qFromAlbumAny');
  } else {
    label = t(CONTEXT_LABEL[kind]);
  }

  return (
    <>
      <span className="q-sec__icon">{contextIcon(kind)}</span>
      <span className="q-sec__label">{label}</span>
    </>
  );
});

export const QueueSection = memo(function QueueSection({
  group,
  count,
  autoplay,
}: {
  group: QueueGroup;
  count: number;
  autoplay: boolean;
}) {
  const t = useT();

  return (
    <div data-ui="queue-section" data-group={group} className="q-sec">
      {group === 'added' ? (
        <>
          <span className="q-sec__icon">
            <ListPlusIcon size={13} />
          </span>
          <span className="q-sec__label">{t('qAdded')}</span>
        </>
      ) : group === 'auto' ? (
        <>
          <span className="q-sec__icon">
            <InfinityIcon size={13} />
          </span>
          <span className="q-sec__label">{t('qAutoplay')}</span>
        </>
      ) : (
        <ContextLabel />
      )}
      {count > 0 && <span className="q-sec__count">{count}</span>}
      <span className="q-spacer" />
      {autoplay && <AutoplaySwitch />}
    </div>
  );
});

export const AutoplayHint = memo(function AutoplayHint() {
  const t = useT();
  const autoplay = useSlice('settings.core', (s) => s?.autoplay ?? true);
  return <p className="q-hint">{autoplay ? t('qAutoplayOn') : t('qAutoplayOff')}</p>;
});
