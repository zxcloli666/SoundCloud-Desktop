import { memo, useCallback, useEffect, useMemo } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { RecapExplorer } from './explorer/RecapExplorer';
import { paletteForMode } from './palettes';
import { RecapBackdrop } from './RecapBackdrop';
import { RecapHeader } from './RecapHeader';
import {
  ClosedWindowPoster,
  InsufficientPlaysView,
  RecapErrorView,
  RecapLoadingView,
  RecapSignedOutView,
} from './RecapStates';
import { autoPreviewForAct, RecapStory } from './story/RecapStory';
import { RecapStudio } from './studio/RecapStudio';
import { type PreviewTarget, useRecapAudio } from './useRecapAudio';
import './Recap.css';

export const RecapPage = memo(function RecapPage() {
  const view = useSlice('ui.recap', (v) => v);

  useEffect(() => {
    const rawYear = new URLSearchParams(window.location.search).get('year');
    const parsedYear = rawYear ? Number.parseInt(rawYear, 10) : Number.NaN;
    const year = Number.isFinite(parsedYear) ? parsedYear : null;
    void rpc('ui.recap_mount', { mounted: true, year }).catch(() => {});
    return () => {
      void rpc('ui.recap_mount', { mounted: false, year: null }).catch(() => {});
    };
  }, []);

  const data = view?.data ?? null;
  const mode = view?.mode ?? 'story';
  const acts = view?.acts ?? [];
  const index = view?.index ?? 0;
  const activeAct = acts[index];

  const palette = useMemo(
    () => paletteForMode(mode, activeAct, data?.archetype.accent_hue),
    [activeAct, data?.archetype.accent_hue, mode],
  );

  const autoTarget = useMemo(() => {
    if (!data || view?.status !== 'ready' || mode !== 'story') return null;
    return autoPreviewForAct(activeAct, data, view.quiz);
  }, [activeAct, data, mode, view?.quiz, view?.status]);

  const audioContextKey = mode === 'story' ? `story:${activeAct ?? ''}` : mode;

  const { activeTrack, isPlaying, playTarget } = useRecapAudio(
    Boolean(view?.muted),
    Boolean(view?.held),
    autoTarget,
    audioContextKey,
  );

  const handlePreview = useCallback(
    (target: PreviewTarget) => {
      if (view?.muted) {
        void rpc('ui.recap_set_muted', { muted: false }).catch(() => {});
      }
      playTarget(target, true);
    },
    [playTarget, view?.muted],
  );

  const hasReadyData = Boolean(data && view?.status === 'ready');
  const displayYear = view?.selected_year ?? view?.window_year ?? data?.year ?? null;

  return (
    <ProfileScope id="recap-page">
      <div data-ui="page" data-page="recap" className={`rc-page rc-page--${mode}`}>
        <RecapBackdrop palette={palette} animate={mode !== 'studio'} />
        <RecapHeader
          year={displayYear}
          availableYears={view?.available_years ?? []}
          mode={mode}
          muted={Boolean(view?.muted)}
          hasData={hasReadyData}
        />

        <div className="rc-body">
          {!view || view.status === 'idle' || view.status === 'loading' ? (
            <RecapLoadingView year={displayYear} />
          ) : !view.logged_in ? (
            <RecapSignedOutView />
          ) : view.status === 'closed' ? (
            <ClosedWindowPoster windowStatus={view.window ?? null} />
          ) : view.status === 'error' ? (
            <RecapErrorView onRetry={() => void rpc('ui.recap_retry').catch(() => {})} />
          ) : view.status === 'insufficient' || !data ? (
            <InsufficientPlaysView
              year={displayYear ?? new Date().getUTCFullYear()}
              plays={data?.totals.plays ?? 0}
              required={data?.min_plays_required ?? 20}
            />
          ) : mode === 'story' ? (
            <RecapStory
              data={data}
              acts={acts}
              index={index}
              held={view.held}
              muted={view.muted}
              quizState={view.quiz}
              activeTrack={activeTrack}
              isAudioPlaying={isPlaying}
              onPreview={handlePreview}
            />
          ) : mode === 'explorer' ? (
            <RecapExplorer data={data} tab={view.explorer_tab} onPreview={handlePreview} />
          ) : (
            <RecapStudio
              data={data}
              template={view.card_template}
              aspect={view.card_aspect}
              shareText={view.share_text}
              shareCopied={view.share_copied}
              shareSaved={view.share_saved}
            />
          )}
        </div>
      </div>
    </ProfileScope>
  );
});
