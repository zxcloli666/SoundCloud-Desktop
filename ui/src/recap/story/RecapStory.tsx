import { memo, useCallback, useEffect, useRef } from 'react';
import { rpc, usePageVisible } from '../../core';
import type { RecapActKind, RecapData, RecapQuizState } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import {
  ChevronLeftIcon,
  ChevronRightIcon,
  imageProxyUrl,
  MusicNoteIcon,
  SafeImg,
  VolumeIcon,
} from '../../ui';
import type { PreviewTarget } from '../useRecapAudio';
import {
  ActOpening,
  ActQuiz,
  ActScale,
  ActTopArtist,
  ActTopArtists,
  ActTopTrack,
  ActTopTracks,
} from './StoryActsCore';
import { ActSignatureMoment, signatureMomentPreview } from './StoryActsDeep';
import { ActArchetypeFinale, ActNightVsDay, ActSoundTwin, ActTasteCoords } from './StoryActsFinal';
import './RecapStory.css';

const HOLD_MS = 240;

function trackTarget(
  tr:
    | {
        urn: string;
        title: string;
        artist_name: string;
        artwork_url?: string | null;
        duration_ms?: number;
        highlight?: { start_ms: number; length_ms: number } | null;
      }
    | undefined,
): PreviewTarget | null {
  if (!tr) return null;
  return {
    urn: tr.urn,
    title: tr.title,
    artistName: tr.artist_name,
    artworkUrl: tr.artwork_url ?? null,
    startMs: tr.highlight?.start_ms ?? 0,
    lengthMs: tr.highlight?.length_ms ?? 20_000,
    durationMs: tr.duration_ms ?? null,
  };
}

function topArtistTarget(data: RecapData): PreviewTarget | null {
  const ar = data.top_artists[0];
  if (!ar?.top_track_urn) return null;
  return {
    urn: ar.top_track_urn,
    title: ar.top_track_title ?? ar.name,
    artistName: ar.name,
    artworkUrl: ar.top_track_artwork_url ?? ar.avatar_url ?? null,
    startMs: ar.top_track_highlight?.start_ms ?? 0,
    lengthMs: ar.top_track_highlight?.length_ms ?? 20_000,
  };
}

export function autoPreviewForAct(
  act: RecapActKind | undefined,
  data: RecapData,
  quizState?: RecapQuizState,
): PreviewTarget | null {
  if (!act) return null;
  switch (act) {
    case 'opening':
    case 'time_and_scale':
      return trackTarget(
        data.top_tracks[3] ?? data.top_tracks[2] ?? data.top_tracks[1] ?? data.top_tracks[0],
      );
    case 'quiz_artist':
      return quizState?.artist_pick ? topArtistTarget(data) : null;
    case 'top_artist':
    case 'top_artists':
      return topArtistTarget(data) ?? trackTarget(data.top_tracks[0]);
    case 'quiz_track':
      return quizState?.track_pick ? trackTarget(data.top_tracks[0]) : null;
    case 'top_track':
    case 'top_tracks':
    case 'archetype_finale':
      return trackTarget(data.top_tracks[0]);
    case 'signature_moment':
      return signatureMomentPreview(data);
    case 'night_vs_day':
      return trackTarget(
        data.insights.contrast_3am_vs_day?.night_track ??
          data.insights.contrast_3am_vs_day?.day_track ??
          undefined,
      );
    case 'sound_twin':
      return trackTarget(data.sound_twin?.shared_tracks[0] ?? data.sound_twin?.gift_tracks[0]);
    case 'taste_coords':
      return trackTarget(
        data.insights.underground?.rarest_gem?.track ??
          data.insights.time_machine?.oldest_track?.track ??
          undefined,
      );
    default: {
      const exhaustive: never = act;
      return exhaustive;
    }
  }
}

export const RecapStory = memo(function RecapStory({
  data,
  acts,
  index,
  held,
  muted,
  quizState,
  activeTrack,
  isAudioPlaying,
  onPreview,
}: {
  data: RecapData;
  acts: RecapActKind[];
  index: number;
  held: boolean;
  muted: boolean;
  quizState: RecapQuizState;
  activeTrack: PreviewTarget | null;
  isAudioPlaying: boolean;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const visible = usePageVisible();
  const pressedAt = useRef(0);
  const activeAct = acts[index];
  const isFirst = index <= 0;
  const isLast = acts.length > 0 && index === acts.length - 1;
  const isQuizUnanswered =
    ((activeAct === 'quiz_track' && !quizState.track_pick) ||
      (activeAct === 'quiz_artist' && !quizState.artist_pick)) &&
    Boolean(data.quiz);
  const paused = held || !visible || isLast || isQuizUnanswered;

  const step = useCallback((delta: number) => {
    void rpc('ui.recap_step', { delta }).catch(() => {});
  }, []);

  const goto = useCallback((idx: number) => {
    void rpc('ui.recap_goto', { index: idx }).catch(() => {});
  }, []);

  const restart = useCallback(() => {
    void rpc('ui.recap_restart').catch(() => {});
  }, []);

  const setHeld = useCallback((next: boolean) => {
    void rpc('ui.recap_set_held', { held: next }).catch(() => {});
  }, []);

  const toggleMute = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      void rpc('ui.recap_set_muted', { muted: !muted }).catch(() => {});
    },
    [muted],
  );

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;
      if (e.key === 'ArrowRight') {
        e.preventDefault();
        step(1);
      } else if (e.key === 'ArrowLeft') {
        e.preventDefault();
        step(-1);
      } else if (e.key === ' ') {
        if (e.target instanceof HTMLElement && e.target.closest('button, a, [role="button"]')) {
          return;
        }
        e.preventDefault();
        setHeld(!held);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [held, setHeld, step]);

  const tapZone = (delta: number) => (e: React.MouseEvent) => {
    if (e.detail === 0 || Date.now() - pressedAt.current < HOLD_MS) {
      step(delta);
    }
  };

  const renderAct = () => {
    if (!activeAct) return null;
    switch (activeAct) {
      case 'opening':
        return <ActOpening data={data} />;
      case 'time_and_scale':
        return <ActScale data={data} />;
      case 'quiz_artist':
        return <ActQuiz data={data} quizState={quizState} kind="artist" />;
      case 'top_artist':
        return <ActTopArtist data={data} onPreview={onPreview} />;
      case 'top_artists':
        return <ActTopArtists data={data} onPreview={onPreview} />;
      case 'quiz_track':
        return <ActQuiz data={data} quizState={quizState} kind="track" />;
      case 'top_track':
        return <ActTopTrack data={data} onPreview={onPreview} />;
      case 'top_tracks':
        return <ActTopTracks data={data} onPreview={onPreview} />;
      case 'signature_moment':
        return <ActSignatureMoment data={data} onPreview={onPreview} />;
      case 'night_vs_day':
        return <ActNightVsDay data={data} onPreview={onPreview} />;
      case 'sound_twin':
        return <ActSoundTwin data={data} onPreview={onPreview} />;
      case 'taste_coords':
        return <ActTasteCoords data={data} onPreview={onPreview} />;
      case 'archetype_finale':
        return <ActArchetypeFinale data={data} onRestart={restart} />;
      default: {
        const exhaustive: never = activeAct;
        return exhaustive;
      }
    }
  };

  const cover = activeTrack ? imageProxyUrl(activeTrack.artworkUrl ?? null, 't200x200') : null;

  return (
    <div className="rc-story" data-ui="recap-story">
      <div className="rc-bars">
        {acts.map((act, i) => (
          <button
            key={act}
            type="button"
            className="rc-bar"
            aria-label={act}
            onClick={() => goto(i)}
          >
            <span
              key={i === index ? `run-${index}` : act}
              className={
                i < index || (i === index && isLast)
                  ? 'rc-bar__fill is-done'
                  : i === index
                    ? paused
                      ? 'rc-bar__fill is-running is-paused'
                      : 'rc-bar__fill is-running'
                    : 'rc-bar__fill'
              }
              onAnimationEnd={i === index && !paused ? () => step(1) : undefined}
            />
          </button>
        ))}
      </div>

      <div
        className="rc-stage"
        onPointerDown={() => {
          pressedAt.current = Date.now();
          setHeld(true);
        }}
        onPointerUp={() => setHeld(false)}
        onPointerLeave={() => setHeld(false)}
        onPointerCancel={() => setHeld(false)}
      >
        {!isFirst && (
          <button
            type="button"
            aria-label={t('back')}
            data-ui="back"
            className="rc-tap rc-tap--prev"
            onClick={tapZone(-1)}
          >
            <span className="rc-tap__arrow">
              <ChevronLeftIcon size={18} />
            </span>
          </button>
        )}
        {!isLast && (
          <button
            type="button"
            aria-label={t('recapNext')}
            className="rc-tap rc-tap--next"
            onClick={tapZone(1)}
          >
            <span className="rc-tap__arrow">
              <ChevronRightIcon size={18} />
            </span>
          </button>
        )}
        <div key={activeAct} className="rc-act-wrap">
          {renderAct()}
        </div>

        {activeTrack?.title && (
          <button
            type="button"
            data-ui="recap-soundtrack"
            className={isAudioPlaying ? 'rc-soundtrack is-live' : 'rc-soundtrack'}
            title={muted ? t('recapSoundOff') : t('recapSoundOn')}
            onPointerDown={(e) => e.stopPropagation()}
            onClick={toggleMute}
          >
            <span className="rc-soundtrack__art">
              {cover ? (
                <SafeImg src={cover} alt="" decoding="async" />
              ) : (
                <MusicNoteIcon size={12} />
              )}
            </span>
            <span className="rc-soundtrack__eq" aria-hidden="true">
              <span />
              <span />
              <span />
            </span>
            <span className="rc-soundtrack__text">
              <span className="rc-soundtrack__title">{activeTrack.title}</span>
              {activeTrack.artistName && (
                <span className="rc-soundtrack__artist"> · {activeTrack.artistName}</span>
              )}
            </span>
            <span className="rc-soundtrack__icon">
              <VolumeIcon size={13} level={muted ? 0 : 70} />
            </span>
          </button>
        )}
      </div>

      <div className="rc-story-foot">
        <span className="rc-mono-foot">
          {String(index + 1).padStart(2, '0')} / {String(acts.length).padStart(2, '0')}
        </span>
        <span className="rc-mono-foot">{t('recapHoldHint')}</span>
      </div>
    </div>
  );
});
