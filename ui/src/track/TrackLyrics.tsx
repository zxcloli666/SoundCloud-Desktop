import { memo, useCallback } from 'react';
import { rpc, useCapabilities, useMobileUi, useSlice } from '../core';
import type { TrackLyricsTab } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  LyricsAlignButton,
  LyricsAttach,
  LyricsOffsetControl,
  PlainLyricsView,
  SyncedLyricsView,
  TimedCommentsRail,
} from '../lyrics';
import {
  Button,
  CloseIcon,
  IconButton,
  LoaderIcon,
  PencilIcon,
  RefreshIcon,
  RotateCcwIcon,
  Segmented,
} from '../ui';
import './TrackLyrics.css';

export const TrackLyricsSection = memo(function TrackLyricsSection() {
  const t = useT();
  const caps = useCapabilities();
  const mobile = useMobileUi();
  const view = useSlice('ui.track_lyrics', (v) => v);
  const urn = view?.urn ?? '';
  const open = view?.open ?? false;
  const tab = view?.tab ?? 'lyrics';
  const entry = useSlice(
    (urn && open ? `lyrics:${urn}` : 'lyrics:') as `lyrics:${string}`,
    (e) => e,
  );
  const editorTab = useSlice('ui.lyrics_editor', (e) => (e?.urn === urn ? (e.tab ?? null) : null));
  const resetting = useSlice('ui.lyrics_editor', (e) => e?.urn === urn && e.busy.kind === 'reset');

  const onSeek = useCallback((seconds: number) => {
    void rpc('ui.track_seek', { seconds: Math.max(0, seconds) }).catch(() => {});
  }, []);

  if (!open || !urn) return null;

  const setTab = (next: TrackLyricsTab) => {
    void rpc('ui.track_set_lyrics_open', { open: true, tab: next }).catch(() => {});
  };
  const close = () => {
    void rpc('ui.track_set_lyrics_open', { open: false, tab: null }).catch(() => {});
  };
  const openEditor = () => {
    void rpc('ui.lyrics_editor_open', { urn, tab: null }).catch(() => {});
  };
  const toggleEditor = () => {
    if (editorTab) {
      void rpc('ui.lyrics_editor_close').catch(() => {});
    } else {
      openEditor();
    }
  };

  return (
    <section data-ui="lyrics" className="tr-lyrics">
      <div className="tr-lyrics__head">
        <Segmented
          value={tab}
          onChange={setTab}
          ariaLabel={t('trLyrics')}
          options={[
            { value: 'lyrics', label: t('trLyrics') },
            { value: 'comments', label: t('trTimedComments') },
          ]}
        />

        <div className="tr-lyrics__tools">
          {tab === 'lyrics' && entry && caps.lyrics_align && !mobile && (
            <LyricsAlignButton urn={urn} entry={entry} variant="compact" />
          )}
          {tab === 'lyrics' && entry?.own && (
            <span data-ui="lyrics-own" className="tr-lyrics__badge">
              {t('trLyricsOwn')}
            </span>
          )}
          {tab === 'lyrics' && entry?.status === 'synced' && (
            <LyricsOffsetControl urn={urn} offset={entry.offset} />
          )}
          {tab === 'lyrics' && entry?.own && (
            <IconButton
              variant="ghost"
              size="sm"
              disabled={resetting}
              aria-label={t('trLyricsReset')}
              title={t('trLyricsReset')}
              icon={
                resetting ? (
                  <LoaderIcon size={13} className="ly-spin" />
                ) : (
                  <RotateCcwIcon size={13} />
                )
              }
              onClick={() => void rpc('ui.lyrics_editor_reset', { urn }).catch(() => {})}
            />
          )}
          {tab === 'lyrics' && (
            <IconButton
              variant="ghost"
              size="sm"
              aria-label={t('trLyricsEdit')}
              title={t('trLyricsEdit')}
              icon={<PencilIcon size={13} />}
              onClick={toggleEditor}
            />
          )}
          <IconButton
            variant="ghost"
            size="sm"
            aria-label={t('trLyricsClose')}
            title={t('trLyricsClose')}
            icon={<CloseIcon size={12} />}
            onClick={close}
          />
        </div>
      </div>

      {editorTab ? (
        <LyricsAttach urn={urn} tab={editorTab} variant="compact" />
      ) : tab === 'comments' ? (
        <TimedCommentsRail urn={urn} onSeek={onSeek} variant="compact" />
      ) : !entry || entry.status === 'loading' ? (
        <p className="tr-lyrics__hint">{t('trLyricsLoading')}</p>
      ) : entry.status === 'pending' ? (
        <div className="tr-lyrics__empty">
          <p className="tr-lyrics__hint">{t('trLyricsPending')}</p>
          <Button variant="ghost" size="sm" onClick={openEditor}>
            {t('trLyricsEdit')}
          </Button>
        </div>
      ) : entry.status === 'error' ? (
        <div className="tr-lyrics__empty">
          <p className="tr-lyrics__hint">{t('trLyricsError')}</p>
          <Button
            variant="ghost"
            size="sm"
            icon={<RefreshIcon size={13} />}
            onClick={() => void rpc('ui.track_retry', { scope: 'lyrics' }).catch(() => {})}
          >
            {t('retry')}
          </Button>
        </div>
      ) : entry.status === 'synced' ? (
        <SyncedLyricsView urn={urn} lines={entry.lines} onSeek={onSeek} variant="compact" />
      ) : entry.status === 'plain' && entry.plain ? (
        <PlainLyricsView text={entry.plain} variant="compact" />
      ) : (
        <div className="tr-lyrics__empty">
          <p className="tr-lyrics__hint">{t('trLyricsEmpty')}</p>
          <Button variant="default" size="sm" onClick={openEditor}>
            {t('trLyricsEdit')}
          </Button>
        </div>
      )}
    </section>
  );
});
