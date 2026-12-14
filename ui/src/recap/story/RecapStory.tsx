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
        artistName: string;
        artworkUrl?: string | null;
        durationMs?: number;
        highlight?: { startMs: number; lengthMs: number } | null;
      }
    | undefined,
): PreviewTarget | null {
  if (!tr) return null;
  return {
    urn: tr.urn,
    title: tr.title,
    artistName: tr.artistName,
    artworkUrl: tr.artworkUrl ?? null,
    startMs: tr.highlight?.startMs ?? 0,
    lengthMs: tr.highlight?.lengthMs ?? 20_000,
    durationMs: tr.durationMs ?? null,
  };
}

function topArtistTarget(data: RecapData): PreviewTarget | null {
  const ar = data.topArtists[0];
  if (!ar?.topTrackUrn) return null;
  return {
    urn: ar.topTrackUrn,
    title: ar.topTrackTitle ?? ar.name,
    artistName: ar.name,
    artworkUrl: ar.topTrackArtworkUrl ?? ar.avatarUrl ?? null,
    startMs: ar.topTrackHighlight?.startMs ?? 0,
    lengthMs: ar.topTrackHighlight?.lengthMs ?? 20_000,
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
    case 'timeAndScale':
      return trackTarget(
        data.topTracks[3] ?? data.topTracks[2] ?? data.topTracks[1] ?? data.topTracks[0],
      );
    case 'quizArtist':
      return quizState?.artistPick ? topArtistTarget(data) : null;
    case 'topArtist':
    case 'topArtists':
      return topArtistTarget(data) ?? trackTarget(data.topTracks[0]);
    case 'quizTrack':
      return quizState?.trackPick ? trackTarget(data.topTracks[0]) : null;
    case 'topTrack':
    case 'topTracks':
    case 'archetypeFinale':
      return trackTarget(data.topTracks[0]);
    case 'signatureMoment':
      return signatureMomentPreview(data);
    case 'nightVsDay':
      return trackTarget(
        data.insights.contrast3amVsDay?.nightTrack ??
          data.insights.contrast3amVsDay?.dayTrack ??
          undefined,
      );
    case 'soundTwin':
      return trackTarget(data.soundTwin?.sharedTracks[0] ?? data.soundTwin?.giftTracks[0]);
    case 'tasteCoords':
      return trackTarget(
        data.insights.underground?.rarestGem?.track ??
          data.insights.timeMachine?.oldestTrack?.track ??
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
    ((activeAct === 'quizTrack' && !quizState.trackPick) ||
      (activeAct === 'quizArtist' && !quizState.artistPick)) &&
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
      case 'timeAndScale':
        return <ActScale data={data} />;
      case 'quizArtist':
        return <ActQuiz data={data} quizState={quizState} kind="artist" />;
      case 'topArtist':
        return <ActTopArtist data={data} onPreview={onPreview} />;
      case 'topArtists':
        return <ActTopArtists data={data} onPreview={onPreview} />;
      case 'quizTrack':
        return <ActQuiz data={data} quizState={quizState} kind="track" />;
      case 'topTrack':
        return <ActTopTrack data={data} onPreview={onPreview} />;
      case 'topTracks':
        return <ActTopTracks data={data} onPreview={onPreview} />;
      case 'signatureMoment':
        return <ActSignatureMoment data={data} onPreview={onPreview} />;
      case 'nightVsDay':
        return <ActNightVsDay data={data} onPreview={onPreview} />;
      case 'soundTwin':
        return <ActSoundTwin data={data} onPreview={onPreview} />;
      case 'tasteCoords':
        return <ActTasteCoords data={data} onPreview={onPreview} />;
      case 'archetypeFinale':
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
