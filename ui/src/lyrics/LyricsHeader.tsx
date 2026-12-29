import { memo } from 'react';
import { useMobileUi } from '../core';
import type { LyricsPanelTab } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CloseIcon, PanelLeftCloseIcon, PanelLeftOpenIcon } from '../ui';
import { VideoToggle } from './VideoToggle';
import './LyricsHeader.css';

export const LyricsHeader = memo(function LyricsHeader({
  urn,
  isLocal,
  hasVideo,
  tab,
  rightPanelOpen,
  onSelectTab,
  onTogglePanel,
  onClose,
}: {
  urn: string;
  isLocal: boolean;
  hasVideo: boolean;
  tab: LyricsPanelTab;
  rightPanelOpen: boolean;
  onSelectTab: (tab: LyricsPanelTab) => void;
  onTogglePanel: () => void;
  onClose: () => void;
}) {
  const t = useT();
  const mobile = useMobileUi();
  const active = mobile || rightPanelOpen;

  return (
    <header className="ly-head">
      <div className="ly-head__tabs" role="tablist" aria-label={t('lyrics')}>
        <button
          type="button"
          role="tab"
          aria-selected={active && tab === 'lyrics'}
          className={active && tab === 'lyrics' ? 'ly-head__tab is-active' : 'ly-head__tab'}
          onClick={() => onSelectTab('lyrics')}
        >
          {t('lyTabLyrics')}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={active && tab === 'comments'}
          className={active && tab === 'comments' ? 'ly-head__tab is-active' : 'ly-head__tab'}
          onClick={() => onSelectTab('comments')}
        >
          {t('lyTabComments')}
        </button>
      </div>

      <div className="ly-head__cluster">
        <VideoToggle urn={urn} isLocal={isLocal} hasVideo={hasVideo} className="ly-glass-btn" />
        {!mobile && (
          <button
            type="button"
            className="ly-glass-btn"
            aria-label={rightPanelOpen ? t('lyHidePanel') : t('lyShowPanel')}
            title={rightPanelOpen ? t('lyHidePanel') : t('lyShowPanel')}
            onClick={onTogglePanel}
          >
            {rightPanelOpen ? <PanelLeftCloseIcon size={17} /> : <PanelLeftOpenIcon size={17} />}
          </button>
        )}
        <button
          type="button"
          className="ly-glass-btn"
          aria-label={t('close')}
          title={t('close')}
          onClick={onClose}
        >
          <CloseIcon size={14} />
        </button>
      </div>
    </header>
  );
});
