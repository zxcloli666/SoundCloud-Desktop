import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { LyricsEditorTab } from '../core/gen/rpc';
import { useT } from '../i18n';
import { ClipboardPasteIcon, LoaderIcon, MicVocalIcon, RotateCcwIcon, SearchIcon } from '../ui';
import { LyricsAttach } from './LyricsAttach';
import { LyricsBar } from './LyricsBar';
import { LyricsOffsetControl } from './LyricsOffsetControl';
import { PlainLyricsView, SyncedLyricsView } from './SyncedLyricsView';
import './LyricsPane.css';

const LyricsMessage = memo(function LyricsMessage({
  title,
  hint,
  onAttach,
  onRetry,
}: {
  title: string;
  hint?: string;
  onAttach?: (tab: LyricsEditorTab) => void;
  onRetry?: () => void;
}) {
  const t = useT();
  return (
    <div className="ly-msg">
      <span className="ly-msg__icon" aria-hidden="true">
        <MicVocalIcon size={40} />
      </span>
      <p className="ly-msg__title">{title}</p>
      {hint && <p className="ly-msg__hint">{hint}</p>}
      <div className="ly-msg__actions">
        {onRetry && (
          <button type="button" onClick={onRetry} className="ly-msg__btn is-primary">
            <RotateCcwIcon size={14} />
            <span>{t('retry')}</span>
          </button>
        )}
        {onAttach && (
          <button
            type="button"
            onClick={() => onAttach('find')}
            className={onRetry ? 'ly-msg__btn' : 'ly-msg__btn is-primary'}
          >
            <SearchIcon size={14} />
            <span>{t('trLyricsFind')}</span>
          </button>
        )}
        {onAttach && (
          <button type="button" onClick={() => onAttach('paste')} className="ly-msg__btn">
            <ClipboardPasteIcon size={14} />
            <span>{t('trLyricsPaste')}</span>
          </button>
        )}
      </div>
    </div>
  );
});

export const LyricsPane = memo(function LyricsPane({
  urn,
  lyricsKey,
  isLocal,
}: {
  urn: string;
  lyricsKey: string | null;
  isLocal: boolean;
}) {
  const t = useT();
  const entry = useSlice((lyricsKey ?? 'lyrics:') as `lyrics:${string}`, (e) => e);
  const editorTab = useSlice('ui.lyrics_editor', (e) => (e?.urn === urn ? (e.tab ?? null) : null));

  const onSeek = useCallback((seconds: number) => {
    void rpc('player.seek', { pos: Math.max(0, seconds) }).catch(() => {});
  }, []);
  const onRetry = useCallback(() => {
    void rpc('lyrics.retry', { urn }).catch(() => {});
  }, [urn]);
  const openEditor = useCallback(
    (tab: LyricsEditorTab | null) => {
      void rpc('ui.lyrics_editor_open', { urn, tab }).catch(() => {});
    },
    [urn],
  );
  const onEdit = useCallback(() => {
    openEditor(null);
  }, [openEditor]);

  if (editorTab && !isLocal) {
    return <LyricsAttach urn={urn} tab={editorTab} variant="panel" />;
  }

  if (isLocal) {
    return <LyricsMessage title={t('trLyricsEmpty')} />;
  }

  if (entry?.status === 'synced' && entry.lines.length > 0) {
    return (
      <>
        <LyricsBar urn={urn} entry={entry} onEdit={onEdit}>
          <LyricsOffsetControl urn={urn} offset={entry.offset} />
        </LyricsBar>
        <SyncedLyricsView urn={urn} lines={entry.lines} onSeek={onSeek} variant="panel" />
      </>
    );
  }

  if (entry?.status === 'plain' && entry.plain) {
    return (
      <>
        <LyricsBar urn={urn} entry={entry} onEdit={onEdit} />
        <PlainLyricsView text={entry.plain} variant="panel" />
      </>
    );
  }

  if (!entry || entry.status === 'loading' || (entry.status === 'pending' && entry.polling)) {
    return (
      <div className="ly-msg">
        <LoaderIcon size={24} className="ly-spin" />
        <p className="ly-msg__sub">{t('trLyricsLoading')}</p>
      </div>
    );
  }

  if (entry.status === 'error') {
    return (
      <LyricsMessage
        title={t('trLyricsError')}
        hint={t('lyLoadErrorHint')}
        onAttach={openEditor}
        onRetry={onRetry}
      />
    );
  }

  if (entry.status === 'pending') {
    return (
      <LyricsMessage
        title={t('trLyricsPending')}
        hint={t('lyPendingHint')}
        onAttach={openEditor}
        onRetry={onRetry}
      />
    );
  }

  return (
    <LyricsMessage title={t('trLyricsEmpty')} hint={t('lyNotFoundHint')} onAttach={openEditor} />
  );
});
