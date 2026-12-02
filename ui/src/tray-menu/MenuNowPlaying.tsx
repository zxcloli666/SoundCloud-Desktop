import { type KeyboardEvent, memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { PlaybackQuality, PlaybackSource } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import {
  Button,
  HeartIcon,
  IconButton,
  NextIcon,
  PauseIcon,
  PlayIcon,
  PrevIcon,
  resolveTrackDisplay,
  Seek,
  UserIcon,
  WaveIcon,
} from '../ui';
import './MenuNowPlaying.css';

const LOCAL_PREFIX = 'local:track:';

const MenuLikeButton = memo(function MenuLikeButton({ urn }: { urn: string }) {
  const t = useT();
  const liked = useSlice(`reaction:${urn}`, (r) => r?.liked ?? false);
  const toggle = () => {
    void rpc('library.like', { urn, on: !liked }).catch(() => {});
  };
  return (
    <IconButton
      variant="ghost"
      size="sm"
      active={liked}
      aria-label={t('like')}
      aria-pressed={liked}
      data-np-control="1"
      icon={<HeartIcon size={14} filled={liked} />}
      onClick={toggle}
    />
  );
});

const MenuScrub = memo(function MenuScrub({ fallbackDuration }: { fallbackDuration: number }) {
  const t = useT();
  const clock = useSlice('player.clock', (c) => c);
  const deckDuration = useSlice('player.deck', (d) => d?.duration ?? null);
  const durationSec = deckDuration ?? fallbackDuration;
  const onSeek = useCallback((pos: number) => {
    void rpc('player.seek', { pos }).catch(() => {});
  }, []);

  return (
    <Seek
      variant="bar"
      clock={clock}
      durationSec={durationSec}
      ariaLabel={t('seek')}
      onSeek={onSeek}
    />
  );
});

type NowSummary = {
  track: string | null;
  playing: boolean;
  quality: PlaybackQuality | null;
  source: PlaybackSource | null;
};

function sameNow(a: NowSummary, b: NowSummary): boolean {
  return (
    a.track === b.track &&
    a.playing === b.playing &&
    a.quality === b.quality &&
    a.source === b.source
  );
}

const MenuTrackCard = memo(function MenuTrackCard({
  urn,
  playing,
  quality,
  source,
}: {
  urn: string;
  playing: boolean;
  quality: PlaybackQuality | null;
  source: PlaybackSource | null;
}) {
  const t = useT();
  const isLocal = urn.startsWith(LOCAL_PREFIX);
  const track = useSlice(`track:${urn}`, (v) => v);
  const local = useSlice(`local_track:${urn}`, (v) => v);
  const info = resolveTrackDisplay(track, local, urn);

  const badge = isLocal
    ? { text: t('cache'), cls: 'tm-badge is-offline' }
    : quality === 'uq'
      ? { text: 'UQ', cls: 'tm-badge is-hq' }
      : quality === 'hq'
        ? { text: 'HQ', cls: 'tm-badge is-hq' }
        : quality === 'sq'
          ? { text: 'SQ', cls: 'tm-badge' }
          : source === 'storage'
            ? { text: t('cache'), cls: 'tm-badge is-offline' }
            : null;

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    const controls = Array.from(
      event.currentTarget.querySelectorAll<HTMLElement>('[data-np-control="1"]:not(:disabled)'),
    );
    const active = document.activeElement as HTMLElement | null;
    const index = active ? controls.indexOf(active) : -1;
    if (index === -1) return;
    event.preventDefault();
    event.stopPropagation();
    const step = event.key === 'ArrowRight' ? 1 : -1;
    controls[(index + step + controls.length) % controls.length]?.focus();
  };

  return (
    <div
      className={playing ? 'tm-np' : 'tm-np is-paused'}
      data-ui="tray-menu-now-playing"
      onKeyDown={onKeyDown}
    >
      <div className="tm-np-top">
        <div className="tm-cover">
          {info.cover ? (
            <img src={info.cover} alt="" width={42} height={42} />
          ) : (
            <div className="tm-cover-placeholder" aria-hidden="true">
              <WaveIcon size={16} />
            </div>
          )}
          <span className="tm-cover-eq" aria-hidden="true">
            <i />
            <i />
            <i />
          </span>
        </div>
        <div className="tm-track-meta">
          <div className="tm-track-title">{info.title}</div>
          {info.artist && <div className="tm-track-artist">{info.artist}</div>}
        </div>
        {!isLocal && <MenuLikeButton urn={urn} />}
      </div>

      <ProfileScope id="menu-scrub">
        <MenuScrub fallbackDuration={info.durationSec} />
      </ProfileScope>

      <div className="tm-transport">
        <div className="tm-transport-side">
          {badge && <span className={badge.cls}>{badge.text}</span>}
        </div>
        <div className="tm-transport-center">
          <IconButton
            variant="ghost"
            size="sm"
            aria-label={t('prev')}
            data-np-control="1"
            data-menu-focus="1"
            icon={<PrevIcon size={14} />}
            onClick={() => void rpc('player.prev').catch(() => {})}
          />
          <IconButton
            variant="solid"
            size="lg"
            round
            aria-label={playing ? t('pause') : t('play')}
            data-np-control="1"
            icon={playing ? <PauseIcon size={13} /> : <PlayIcon size={13} />}
            onClick={() => void rpc('player.toggle').catch(() => {})}
          />
          <IconButton
            variant="ghost"
            size="sm"
            aria-label={t('next')}
            data-np-control="1"
            icon={<NextIcon size={14} />}
            onClick={() => void rpc('player.next').catch(() => {})}
          />
        </div>
        <div className="tm-transport-side is-right" />
      </div>
    </div>
  );
});

export const MenuNowPlaying = memo(function MenuNowPlaying() {
  const t = useT();
  const loggedIn = useSlice('auth.session', (s) => s?.loggedIn ?? true);
  const now = useSlice(
    'player.now',
    (v): NowSummary => ({
      track: v?.track ?? null,
      playing: v?.playing ?? false,
      quality: v?.quality ?? null,
      source: v?.source ?? null,
    }),
    sameNow,
  );

  if (!loggedIn) {
    return (
      <div className="tm-empty-card" data-ui="tray-menu-signed-out">
        <div className="tm-empty-left">
          <span className="tm-empty-icon" aria-hidden="true">
            <UserIcon size={15} />
          </span>
          <div className="tm-empty-text">
            <div className="tm-empty-title">{t('signInPrompt')}</div>
            <div className="tm-empty-sub">{t('signInSub')}</div>
          </div>
        </div>
        <Button
          variant="primary"
          size="sm"
          pill
          data-menu-focus="1"
          onClick={() => {
            void rpc('tray.show_window').catch(() => {});
            void rpc('tray.hide_menu').catch(() => {});
          }}
        >
          {t('signIn')}
        </Button>
      </div>
    );
  }

  if (!now.track) {
    return (
      <div className="tm-empty-card" data-ui="tray-menu-empty">
        <div className="tm-empty-left">
          <span className="tm-empty-icon" aria-hidden="true">
            <WaveIcon size={15} />
          </span>
          <div className="tm-empty-text">
            <div className="tm-empty-title">{t('nothingPlaying')}</div>
          </div>
        </div>
        <Button
          variant="primary"
          size="sm"
          pill
          data-menu-focus="1"
          onClick={() => void rpc('library.play_featured').catch(() => {})}
        >
          {t('myWave')}
        </Button>
      </div>
    );
  }

  return (
    <MenuTrackCard
      urn={now.track}
      playing={now.playing}
      quality={now.quality}
      source={now.source}
    />
  );
});
