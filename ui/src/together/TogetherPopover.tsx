import { memo, useCallback } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { LiveView } from './LiveView';
import { OpenRooms } from './OpenRooms';
import { ReportBackdropModal } from './ReportBackdropModal';
import { RoomBackdropPicker } from './RoomBackdropPicker';
import { StartView } from './StartView';
import './together.css';
import './together-start.css';
import './together-live.css';
import './together-rules.css';
import './together-members.css';
import './together-open.css';
import './together-open-meta.css';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

export const TogetherHost = memo(function TogetherHost() {
  const open = useSlice('ui.together_shell', (s) => s?.open ?? false);
  const view = useSlice('ui.together_shell', (s) => s?.view ?? 'start');

  const close = useCallback(() => {
    void rpc('ui.together_set_open', { open: false, view: null }).catch(() => {});
  }, []);

  return (
    <>
      {open &&
        createPortal(
          <div
            className="tg-overlay"
            onMouseDown={(e) => {
              if (e.target === e.currentTarget) close();
            }}
          >
            <div className="tg-popover" role="dialog" aria-modal="false">
              <div className="tg-popover__sheen" aria-hidden="true" />
              {view === 'live' ? (
                <LiveView />
              ) : view === 'openRooms' ? (
                <OpenRooms />
              ) : (
                <ProfileScope id="together-start">
                  <StartView />
                </ProfileScope>
              )}
            </div>
          </div>,
          portalRoot(),
        )}
      <RoomBackdropPicker />
      <ReportBackdropModal />
    </>
  );
});
