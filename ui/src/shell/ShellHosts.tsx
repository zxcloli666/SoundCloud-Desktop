import { memo } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { Button } from '../ui';
import './ShellHosts.css';

export { ClosePromptModal } from './ClosePromptModal';
export { KeybindingsModal } from './KeybindingsModal';
export { QueueDrawer } from './QueueDrawer';
export { ToastHost } from './ToastHost';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

export const ThemeTryBar = memo(function ThemeTryBar() {
  const t = useT();
  const trial = useSlice('themes.trial', (s) => s?.active ?? null);
  if (!trial) return null;

  return createPortal(
    <div className="sh-try-wrap">
      <div className="sh-try-bar">
        <span className="sh-try-bar__time">{trial.remaining_secs}s</span>
        <span className="sh-try-bar__name">{trial.name}</span>
        <Button
          variant="ghost"
          size="sm"
          onClick={() => void rpc('themes.try_revert').catch(() => {})}
        >
          {t('themeRevert')}
        </Button>
        <Button
          variant="primary"
          size="sm"
          onClick={() => void rpc('themes.try_keep').catch(() => {})}
        >
          {t('themeKeep')}
        </Button>
      </div>
    </div>,
    portalRoot(),
  );
});
