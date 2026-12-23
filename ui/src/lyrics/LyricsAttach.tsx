import { memo, useCallback } from 'react';
import { rpc } from '../core';
import type { LyricsEditorTab } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CloseIcon, Segmented } from '../ui';
import { LyricsFindTab } from './LyricsFind';
import { LyricsPasteTab } from './LyricsPaste';
import './LyricsAttach.css';

export const LyricsAttach = memo(function LyricsAttach({
  urn,
  tab,
  variant = 'panel',
}: {
  urn: string;
  tab: LyricsEditorTab;
  variant?: 'panel' | 'compact';
}) {
  const t = useT();

  const onClose = useCallback(() => {
    void rpc('ui.lyrics_editor_close').catch(() => {});
  }, []);

  const onTab = useCallback(
    (next: LyricsEditorTab) => {
      void rpc('ui.lyrics_editor_set_tab', { urn, tab: next }).catch(() => {});
    },
    [urn],
  );

  const onSwitchPaste = useCallback(() => {
    onTab('paste');
  }, [onTab]);

  return (
    <div
      data-ui="lyrics-attach"
      className={variant === 'compact' ? 'ly-attach ly-attach--compact' : 'ly-attach'}
    >
      <div className="ly-attach__head">
        <Segmented
          value={tab}
          onChange={onTab}
          ariaLabel={t('trLyricsEdit')}
          options={[
            { value: 'find', label: t('trLyricsFind') },
            { value: 'paste', label: t('trLyricsPaste') },
          ]}
        />
        <button
          type="button"
          className="ly-attach__close"
          aria-label={t('close')}
          title={t('close')}
          onClick={onClose}
        >
          <CloseIcon size={12} />
        </button>
      </div>
      {tab === 'find' ? (
        <LyricsFindTab urn={urn} onSwitchPaste={onSwitchPaste} />
      ) : (
        <LyricsPasteTab key={urn} urn={urn} onCancel={onClose} />
      )}
    </div>
  );
});
