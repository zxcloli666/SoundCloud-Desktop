import { memo, useEffect, useMemo, useRef } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { navigate } from '../router';
import { openStar } from '../star';
import { IslandCard, type IslandHandlers } from './island/IslandCard';
import './voice.css';
import './island.css';
import './island-views.css';
import './island-chat.css';

function isEditable(target: EventTarget | null): boolean {
  const el = target as HTMLElement | null;
  return Boolean(
    el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || el.isContentEditable),
  );
}

export const VoiceIsland = memo(function VoiceIsland() {
  const island = useSlice('ui.voice_island', (v) => v);
  const islandRef = useRef(island);
  islandRef.current = island;

  const shown = island?.shown ?? false;
  const viewKind = island?.view.kind ?? 'hidden';
  const mac = island?.mac ?? false;

  const handlers = useMemo<IslandHandlers>(
    () => ({
      onClose: () => void rpc('voice.island_close').catch(() => {}),
      onStop: () => void rpc('voice.stop').catch(() => {}),
      onUndo: (id) => void rpc('voice.undo', { id }).catch(() => {}),
      onPick: (choice) => void rpc('voice.answer', { choice }).catch(() => {}),
      onFind: (query) => {
        void rpc('ui.voice_search', { query }).catch(() => {});
        navigate('/search');
      },
      onFix: (code) => {
        void rpc('ui.voice_fix_error', { code })
          .then((outcome) => {
            if (outcome.openStar) {
              openStar({ intent: 'buy' });
              return;
            }
            if (outcome.navigate) {
              if (outcome.settingsSection) {
                void rpc('ui.set_route', {
                  pathname: outcome.navigate,
                  settingsSection: outcome.settingsSection,
                }).catch(() => {});
              }
              navigate(outcome.navigate);
            }
          })
          .catch(() => {});
      },
      onOpenSettings: () => {
        void rpc('ui.set_route', {
          pathname: '/settings',
          settingsSection: 'voice',
        }).catch(() => {});
        navigate('/settings');
      },
    }),
    [],
  );

  useEffect(() => {
    if (viewKind === 'hidden') return;
    const onKey = (e: KeyboardEvent) => {
      if (isEditable(e.target)) return;
      const cur = islandRef.current;
      if (!cur || cur.view.kind === 'hidden') return;
      if (e.key === 'Escape') {
        e.stopPropagation();
        handlers.onClose();
        return;
      }
      if (cur.view.kind === 'asking' && (e.key === '1' || (e.key === '2' && cur.view.second))) {
        e.preventDefault();
        e.stopPropagation();
        handlers.onPick(e.key === '1' ? 'first' : 'second');
        return;
      }
      if (cur.undoId && e.code === 'KeyZ' && (mac ? e.metaKey : e.ctrlKey)) {
        e.preventDefault();
        handlers.onUndo(cur.undoId);
      }
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [viewKind, mac, handlers]);

  if (!island || !shown) return null;

  return (
    <div
      className="vx-island-wrap"
      onMouseEnter={() => void rpc('voice.island_hold', { on: true }).catch(() => {})}
      onMouseLeave={() => void rpc('voice.island_hold', { on: false }).catch(() => {})}
    >
      <ProfileScope id="voice-island">
        <IslandCard island={island} handlers={handlers} />
      </ProfileScope>
    </div>
  );
});
