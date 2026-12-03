import { memo, useCallback, useEffect, useRef } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { navigate } from '../router';
import {
  Button,
  ChevronDownIcon,
  ChevronUpIcon,
  Empty,
  formatTime,
  HeadphonesIcon,
  HeartIcon,
  imageProxyUrl,
  LayoutGridIcon,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  PlaylistAddIcon,
  SearchIcon,
  Skeleton,
  VideoLoadMark,
  VideoSlot,
  WaveIcon,
} from '../ui';
import './SearchMoments.css';
import './SearchMomentsChrome.css';

const TILT = [-9, -4.5, 0, 4.5, 9];

const MomentLikeLeaf = memo(function MomentLikeLeaf({ urn }: { urn: string }) {
  const t = useT();
  const liked = useSlice(`reaction:${urn}`, (r) => r?.liked ?? false);

  return (
    <button
      type="button"
      data-ui="like-button"
      aria-label={liked ? t('unlike') : t('like')}
      title={liked ? t('unlike') : t('like')}
      className={liked ? 'sr-mo-circle is-liked' : 'sr-mo-circle'}
      onClick={() => void rpc('library.like', { urn, on: !liked }).catch(() => {})}
    >
      <HeartIcon size={17} filled={liked} />
    </button>
  );
});

const MomentPlayBadge = memo(function MomentPlayBadge({ urn }: { urn: string }) {
  const playing = useSlice(
    'player.preview',
    (p) => p?.phase === 'playing' && p.kind === 'moment' && p.urn === urn,
  );
  return (
    <span
      data-scheme="dark"
      className={playing ? 'sr-mo-badge is-playing' : 'sr-mo-badge'}
      aria-hidden="true"
    >
      <span className="sr-mo-badge__btn">
        {playing ? <PauseIcon size={26} /> : <PlayIcon size={26} />}
      </span>
    </span>
  );
});

export const SearchMoments = memo(function SearchMoments() {
  const t = useT();
  const data = useSlice('ui.search_moments', (s) => s);
  const currentNow = useSlice('player.now', (n) => n?.track ?? null);
  const wheelAt = useRef(0);

  const step = useCallback((delta: -1 | 1) => {
    void rpc('ui.search_moments_step', { delta }).catch(() => {});
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;
      if (e.code === 'ArrowDown') {
        e.preventDefault();
        step(1);
      } else if (e.code === 'ArrowUp') {
        e.preventDefault();
        step(-1);
      } else if (e.code === 'Space') {
        e.preventDefault();
        void rpc('ui.search_moments_toggle').catch(() => {});
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [step]);

  if (!data) return null;

  const active = data.tracks[data.index];
  const next = data.tracks[data.index + 1];
  const maxIdx = data.tail ? data.tracks.length : Math.max(0, data.tracks.length - 1);

  return (
    <ProfileScope id="search-moments">
      <div
        data-ui="search-moments"
        className="sr-mo"
        onWheel={(e) => {
          const now = performance.now();
          if (now - wheelAt.current < 320 || Math.abs(e.deltaY) < 28) return;
          wheelAt.current = now;
          step(e.deltaY > 0 ? 1 : -1);
        }}
      >
        {data.status === 'loading' ? (
          <div className="sr-mo-loading">
            <Skeleton width={320} height={320} radius={28} />
            <div className="sr-mo-loading__copy">
              <Skeleton width={260} height={32} radius={10} />
              <Skeleton width={140} height={18} radius={8} />
              <Skeleton width={190} height={42} radius={999} />
            </div>
          </div>
        ) : data.status === 'empty' ? (
          <div className="sr-state-wrap">
            <Empty
              icon={<SearchIcon size={24} />}
              title={t('searchViewEmpty', { query: data.query })}
              actionLabel={t('searchViewCovers')}
              actionIcon={<LayoutGridIcon size={14} />}
              onAction={() => void rpc('library.search_prefs', { view: 'covers' }).catch(() => {})}
            />
          </div>
        ) : (
          <div data-ui="moments-stage" className="sr-mo-stage">
            {active ? (
              <article data-ui="moment-card" className="sr-mo-card">
                <button
                  type="button"
                  className="sr-mo-cover"
                  aria-label={t('play')}
                  onClick={() => void rpc('ui.search_moments_toggle').catch(() => {})}
                >
                  {active.coverRaw ? (
                    <img
                      src={imageProxyUrl(active.coverRaw, 't500x500') ?? undefined}
                      alt=""
                      decoding="async"
                      draggable={false}
                      className="sr-mo-cover__img"
                    />
                  ) : (
                    <span className="sr-mo-cover__fb">
                      <MusicNoteIcon size={40} />
                    </span>
                  )}
                  <VideoSlot host="moments" active={active.hasVideo} />
                  <MomentPlayBadge urn={active.urn} />
                  <VideoLoadMark host="moments" className="sr-mo-vload" />
                </button>

                <div className="sr-mo-info">
                  <h2 className="sr-mo-title">{active.title}</h2>
                  <button
                    type="button"
                    className="sr-mo-artist"
                    onClick={() =>
                      active.artistUrn && navigate(`/user/${encodeURIComponent(active.artistUrn)}`)
                    }
                  >
                    {active.artist}
                  </button>
                  <div className="sr-mo-window">
                    <span>{formatTime(active.startMs / 1000)}</span>
                    <span className="sr-mo-window__bar" />
                    <span>{formatTime(active.endMs / 1000)}</span>
                  </div>
                  <div className="sr-mo-acts">
                    <MomentLikeLeaf urn={active.urn} />
                    <button
                      type="button"
                      className="sr-mo-circle"
                      title={t('addToPlaylist')}
                      aria-label={t('addToPlaylist')}
                      onClick={() =>
                        void rpc('ui.open_playlist_picker', { urn: active.urn }).catch(() => {})
                      }
                    >
                      <PlaylistAddIcon size={17} />
                    </button>
                    <button
                      type="button"
                      data-ui="moment-listen-full"
                      className="sr-mo-full"
                      onClick={() =>
                        void rpc('ui.search_moments_listen_full', { urn: active.urn }).catch(
                          () => {},
                        )
                      }
                    >
                      <HeadphonesIcon size={16} />
                      <span>
                        {currentNow === active.urn
                          ? t('searchMomentsInPlayer')
                          : t('searchMomentsListenFull')}
                      </span>
                    </button>
                  </div>
                </div>
              </article>
            ) : (
              <div data-ui="search-wave-tail" className="sr-mo-tail">
                <div className="sr-mo-tail__fan">
                  {data.tailCovers.slice(0, 5).map((raw, i) => {
                    const src = imageProxyUrl(raw, 't300x300');
                    return (
                      <span
                        key={`${raw ?? 'c'}-${i}`}
                        className="sr-mo-tail__cover"
                        style={{ transform: `rotate(${TILT[i] ?? 0}deg)` }}
                      >
                        {src ? <img src={src} alt="" draggable={false} /> : <span />}
                      </span>
                    );
                  })}
                </div>
                <Button
                  variant="primary"
                  size="md"
                  pill
                  disabled={data.waveBusy}
                  icon={<WaveIcon size={16} />}
                  onClick={() => void rpc('ui.search_moments_continue_wave').catch(() => {})}
                >
                  {t('searchViewContinueWave')}
                </Button>
              </div>
            )}

            <nav data-ui="moments-rail" className="sr-mo-rail">
              <button
                type="button"
                className="sr-mo-rail__btn"
                disabled={data.index === 0}
                aria-label={t('prev')}
                title={t('prev')}
                onClick={() => step(-1)}
              >
                <ChevronUpIcon size={17} />
              </button>
              <span className="sr-mo-rail__count">
                {Math.min(data.index + 1, Math.max(1, data.tracks.length))}/
                {Math.max(1, data.tracks.length)}
              </span>
              <button
                type="button"
                className="sr-mo-rail__btn"
                disabled={data.index >= maxIdx}
                aria-label={t('next')}
                title={t('next')}
                onClick={() => step(1)}
              >
                <ChevronDownIcon size={17} />
              </button>
            </nav>

            {next && (
              <button type="button" className="sr-mo-peek" onClick={() => step(1)}>
                {next.coverRaw ? (
                  <img
                    src={imageProxyUrl(next.coverRaw, 't67x67') ?? undefined}
                    alt=""
                    className="sr-mo-peek__img"
                  />
                ) : (
                  <span className="sr-mo-peek__fb" />
                )}
                <span className="sr-mo-peek__title">{next.title}</span>
                <ChevronDownIcon size={14} />
              </button>
            )}
          </div>
        )}
      </div>
    </ProfileScope>
  );
});
