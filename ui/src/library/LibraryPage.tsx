import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { LibraryHubBlockEntry } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { CheckIcon, Menu, MenuItem, MenuSeparator } from '../ui';
import { BLOCK_LABELS, LibraryHubBody } from './LibraryHubBody';
import { ProfileGate } from './LibraryNotices';
import { SoundPrintMasthead } from './SoundPrintMasthead';
import './LibraryPage.css';

const EMPTY_ALL: LibraryHubBlockEntry[] = [];

export const LibraryPage = memo(function LibraryPage() {
  const t = useT();
  const hasUser = useSlice('ui.library_layout', (l) => Boolean(l?.username));
  const allBlocks = useSlice('ui.library_layout', (l) => l?.allBlocks ?? EMPTY_ALL);
  const tint = useSlice('ui.library_hub', (h) => h?.soundprint.tint ?? null);
  const pageRef = useRef<HTMLDivElement | null>(null);
  const [menuAt, setMenuAt] = useState<{ x: number; y: number } | null>(null);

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

  const onContextMenu = useCallback((event: React.MouseEvent) => {
    if (event.defaultPrevented) return;
    event.preventDefault();
    setMenuAt({ x: event.clientX, y: event.clientY });
  }, []);

  const closeMenu = useCallback(() => setMenuAt(null), []);

  return (
    <ProfileScope id="library-page">
      <div
        ref={pageRef}
        data-ui="page"
        data-page="library"
        className="lib-page"
        onContextMenu={onContextMenu}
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

        <Menu
          open={menuAt !== null}
          point={menuAt}
          ariaLabel={t('libBlocksMenu')}
          onClose={closeMenu}
        >
          {allBlocks.map((entry) => (
            <MenuItem
              key={entry.id}
              label={t(BLOCK_LABELS[entry.id])}
              active={!entry.hidden}
              right={!entry.hidden ? <CheckIcon size={13} /> : undefined}
              onClick={() => void rpc('ui.library_toggle_block', { id: entry.id }).catch(() => {})}
            />
          ))}
          <MenuSeparator />
          <MenuItem
            label={t('homeLayoutReset')}
            onClick={() => {
              void rpc('ui.library_reset_blocks').catch(() => {});
              closeMenu();
            }}
          />
        </Menu>
      </div>
    </ProfileScope>
  );
});
