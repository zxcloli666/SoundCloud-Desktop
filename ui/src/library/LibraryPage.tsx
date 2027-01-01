import { memo, useEffect, useRef } from 'react';
import { rpc, useMobileUi, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { openLayoutContextMenu } from '../player/LayoutContextMenu';
import { LibraryHubBody } from './LibraryHubBody';
import { ProfileGate } from './LibraryNotices';
import { MobileLibraryPage } from './MobileLibraryPage';
import { SoundPrintMasthead } from './SoundPrintMasthead';
import './LibraryPage.css';

function openLibraryMenu(event: React.MouseEvent) {
  if (!event.defaultPrevented) openLayoutContextMenu('library', event);
}

const DesktopLibraryPage = memo(function DesktopLibraryPage() {
  const hasUser = useSlice('ui.library_layout', (l) => Boolean(l?.username));
  const tint = useSlice('ui.library_hub', (h) => h?.soundprint.tint ?? null);
  const pageRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    void rpc('ui.library_mount', { mode: 'hub' }).catch(() => {});
    return () => {
      void rpc('ui.library_mount', { mode: 'none' }).catch(() => {});
    };
  }, []);

  useEffect(() => {
    if (window.location.hash !== '#soundprint') return;
    document.getElementById('soundprint')?.scrollIntoView({ block: 'start' });
  }, []);

  useEffect(() => {
    const el = pageRef.current;
    if (!el) return;
    if (tint) el.style.setProperty('--lib-tint', tint);
    else el.style.removeProperty('--lib-tint');
  }, [tint]);

  return (
    <ProfileScope id="library-page">
      <div
        ref={pageRef}
        data-ui="page"
        data-page="library"
        className="lib-page"
        onContextMenu={openLibraryMenu}
      >
        <div className="lib-inner">
          {!hasUser ? (
            <ProfileGate />
          ) : (
            <>
              <ProfileScope id="library-masthead">
                <SoundPrintMasthead />
              </ProfileScope>
              <LibraryHubBody />
            </>
          )}
        </div>
      </div>
    </ProfileScope>
  );
});

export const LibraryPage = memo(function LibraryPage() {
  const mobile = useMobileUi();
  return mobile ? <MobileLibraryPage /> : <DesktopLibraryPage />;
});
