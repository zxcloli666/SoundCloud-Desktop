import { memo } from 'react';
import { rpc, useMobileUi, useSlice } from '../core';
import type { LyricsPanelTab } from '../core/gen/rpc';
import { useT } from '../i18n';
import { AudioLinesIcon, CloseIcon, ImageIcon, PanelLeftCloseIcon, PanelLeftOpenIcon } from '../ui';
import { VideoToggle } from './VideoToggle';
import './LyricsHeader.css';

export const LyricsHeader = memo(function LyricsHeader({
  urn,
  isLocal,
  hasVideo,
  tab,
  rightPanelOpen,
  visualizerEnabled,
  onOpenQuote,
  onSelectTab,
  onTogglePanel,
  onClose,
}: {
  urn: string;
  isLocal: boolean;
  hasVideo: boolean;
  tab: LyricsPanelTab;
  rightPanelOpen: boolean;
  visualizerEnabled: boolean;
  onOpenQuote: () => void;
  onSelectTab: (tab: LyricsPanelTab) => void;
  onTogglePanel: () => void;
  onClose: () => void;
}) {
  const t = useT();
  const mobile = useMobileUi();
  const active = mobile || rightPanelOpen;
  const visStyle = useSlice('settings.desktop', (s) => s?.lyrics_visualizer_style ?? 'bars');

  return (
    <header className={mobile ? 'ly-head is-mobile' : 'ly-head'}>
      <div className="ly-head__cluster">
        {visualizerEnabled && (
          <button
            type="button"
            className="ly-glass-btn"
            data-ui="lyrics-vis-switch"
            aria-label={t('stLyricsVisStyle')}
            title={visStyle === 'trap_nation' ? t('stLyricsVisBars') : t('stLyricsVisTrapNation')}
            onClick={() =>
              void rpc('settings.desktop_patch', {
                lyrics_visualizer_style: visStyle === 'trap_nation' ? 'bars' : 'trap_nation',
              }).catch(() => {})
            }
          >
            <AudioLinesIcon size={15} />
          </button>
        )}
        <button
          type="button"
          className="ly-glass-btn"
          data-ui="lyrics-quote-card"
          aria-label={t('lyQuoteCardTitle')}
          title={t('lyQuoteCardTitle')}
          onClick={onOpenQuote}
        >
          <ImageIcon size={15} />
        </button>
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
      </div>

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

      <button
        type="button"
        className="ly-glass-btn ly-head__close"
        aria-label={t('close')}
        title={t('close')}
        onClick={onClose}
      >
        <CloseIcon size={14} />
      </button>
    </header>
  );
});
