import { memo, useCallback, useEffect, useRef } from 'react';
import { rpc, usePageVisible } from '../../core';
import type { RecapActKind, RecapData, RecapQuizState } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { ChevronLeftIcon, ChevronRightIcon } from '../../ui';
import type { PreviewTarget } from '../useRecapAudio';
import { ActOpening, ActQuiz, ActScale, ActTopArtist, ActTopTrack } from './StoryActsCore';
import {
  ActDesktopCrown,
  ActDropTrap,
  ActObsessions,
  ActSonicDna,
  ActSonicGalaxy,
} from './StoryActsDeep';
import {
  ActArchetypeFinale,
  ActRhythmRecords,
  ActSoundTwin,
  ActTasteCoords,
  ActTwelveEras,
} from './StoryActsFinal';
import './RecapStory.css';

const HOLD_MS = 240;

export function autoPreviewForAct(
  act: RecapActKind | undefined,
  data: RecapData,
): PreviewTarget | null {
  if (!act) return null;
  switch (act) {
    case 'opening':
    case 'timeAndScale':
    case 'topTracks': {
      const tr = data.topTracks[0];
      return tr
        ? {
            urn: tr.urn,
            startMs: tr.highlight?.startMs ?? 0,
            lengthMs: tr.highlight?.lengthMs ?? 20_000,
            durationMs: tr.durationMs,
          }
        : null;
    }
    case 'topArtist': {
      const ar = data.topArtists[0];
      return ar?.topTrackUrn
        ? {
            urn: ar.topTrackUrn,
            startMs: ar.topTrackHighlight?.startMs ?? 0,
            lengthMs: ar.topTrackHighlight?.lengthMs ?? 20_000,
          }
        : null;
    }
    case 'dropTrap': {
      const trap = data.insights.dropTrap;
      return trap
        ? {
            urn: trap.track.urn,
            startMs: trap.momentMs,
            lengthMs: 20_000,
            durationMs: trap.track.durationMs,
          }
        : null;
    }
    case 'crownAndSecrets': {
      const ref =
        data.insights.desktopCrown?.track ??
        data.insights.secretObsession?.track ??
        data.insights.untouchableTrack?.track;
      return ref
        ? {
            urn: ref.urn,
            startMs: ref.highlight?.startMs ?? 0,
            lengthMs: ref.highlight?.lengthMs ?? 20_000,
            durationMs: ref.durationMs,
          }
        : null;
    }
    case 'soundTwin': {
      const tr = data.soundTwin?.giftTracks[0] ?? data.soundTwin?.sharedTracks[0];
      return tr
        ? {
            urn: tr.urn,
            startMs: tr.highlight?.startMs ?? 0,
            lengthMs: tr.highlight?.lengthMs ?? 20_000,
            durationMs: tr.durationMs,
          }
        : null;
    }
    case 'quizArtist':
    case 'quizTrack':
    case 'archetypeFinale':
      return null;
    case 'nightVsDay':
    case 'obsessions':
    case 'erasAndPivot':
    case 'sonicGalaxy':
    case 'undergroundAndTime': {
      const tr = data.topTracks[1] ?? data.topTracks[0];
      return tr
        ? {
            urn: tr.urn,
            startMs: tr.highlight?.startMs ?? 0,
            lengthMs: tr.highlight?.lengthMs ?? 20_000,
            durationMs: tr.durationMs,
          }
        : null;
    }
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
  quizState,
  onPreview,
}: {
  data: RecapData;
  acts: RecapActKind[];
  index: number;
  held: boolean;
  quizState: RecapQuizState;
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
        e.preventDefault();
        setHeld(!held);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [held, setHeld, step]);

  const tapZone = (delta: number) => () => {
    if (Date.now() - pressedAt.current < HOLD_MS) {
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
      case 'dropTrap':
        return <ActDropTrap data={data} onPreview={onPreview} />;
      case 'quizArtist':
        return <ActQuiz data={data} quizState={quizState} kind="artist" />;
      case 'topArtist':
        return <ActTopArtist data={data} onPreview={onPreview} />;
      case 'quizTrack':
        return <ActQuiz data={data} quizState={quizState} kind="track" />;
      case 'topTracks':
        return <ActTopTrack data={data} onPreview={onPreview} />;
      case 'crownAndSecrets':
        return data.insights.desktopCrown ? (
          <ActDesktopCrown data={data} onPreview={onPreview} />
        ) : (
          <ActObsessions data={data} onPreview={onPreview} />
        );
      case 'nightVsDay':
        return <ActRhythmRecords data={data} onPreview={onPreview} />;
      case 'obsessions':
        return <ActObsessions data={data} onPreview={onPreview} />;
      case 'erasAndPivot':
        return <ActTwelveEras data={data} onPreview={onPreview} />;
      case 'sonicGalaxy':
        return data.sonic.galaxy.length > 0 ? (
          <ActSonicGalaxy data={data} onPreview={onPreview} />
        ) : (
          <ActSonicDna data={data} onPreview={onPreview} />
        );
      case 'undergroundAndTime':
        return <ActTasteCoords data={data} onPreview={onPreview} />;
      case 'soundTwin':
        return <ActSoundTwin data={data} onPreview={onPreview} />;
      case 'archetypeFinale':
        return <ActArchetypeFinale data={data} onRestart={restart} />;
      default: {
        const exhaustive: never = activeAct;
        return exhaustive;
      }
    }
  };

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
