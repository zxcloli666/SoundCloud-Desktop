import { type MouseEvent, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerClock, PlayerDeck, PlayerNow, Reaction } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import * as store from '../core/store';
import { extrapolatePosition, useThemeCss, useThemeLook } from '../ui';
import { DeckBezel } from './DeckBezel';
import { DeckHeader } from './DeckHeader';
import { DeckReactions } from './DeckReactions';
import { DeckSeek } from './DeckSeek';
import { DeckTransport } from './DeckTransport';
import { DeckUpNext } from './DeckUpNext';
import { DeckVolume } from './DeckVolume';

type SurfacePrefs = {
  opacity: number | null;
  solid: boolean;
  perfMode: string | undefined;
};

function sameSurface(a: SurfacePrefs, b: SurfacePrefs): boolean {
  return a.opacity === b.opacity && a.solid === b.solid && a.perfMode === b.perfMode;
}

function stockOpacity(perfMode: string | undefined): number {
  return perfMode === 'light' ? 0.92 : 0.82;
}

function applySurface(prefs: SurfacePrefs) {
  const stock = stockOpacity(prefs.perfMode);
  const alpha = prefs.opacity ?? stock;
  const root = document.documentElement;
  root.style.setProperty('--tp-card-fade', String(Math.min(1, alpha / stock)));
  root.style.setProperty('--tp-card-fill', String(Math.max(0, (alpha - stock) / (1 - stock))));
  root.toggleAttribute('data-tp-solid', prefs.solid);
}

function shouldStartDrag(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return true;
  if (target.closest('button, input, a, [role="slider"], [role="radio"]')) return false;
  return true;
}

function startDrag(event: MouseEvent<HTMLDivElement>) {
  if (event.button === 0 && event.detail === 1 && shouldStartDrag(event.target)) {
    void rpc('tray.start_drag').catch(() => {});
  }
}

export function TrayApp() {
  useThemeLook();
  useThemeCss('tray');

  const surface = useSlice(
    'settings.desktop',
    (s): SurfacePrefs => ({
      opacity: s?.miniPlayerOpacity ?? null,
      solid: s?.miniPlayerSolid ?? false,
      perfMode: s?.perfMode,
    }),
    sameSurface,
  );

  const auraColor = useSlice('palette.current', (p) => {
    const cover = p?.cover;
    if (!cover) return null;
    if (cover.accent) return cover.accent;
    const [r, g, b] = cover.primary;
    return `rgb(${r} ${g} ${b} / 0.55)`;
  });

  useEffect(() => {
    applySurface(surface);
  }, [surface]);

  useEffect(() => {
    const report = () => {
      void rpc('tray.report_dpr', { dpr: window.devicePixelRatio || 1 }).catch(() => {});
    };
    report();
    let media: MediaQueryList | null = null;
    const watch = () => {
      media?.removeEventListener('change', onChange);
      media = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
      media.addEventListener('change', onChange);
    };
    const onChange = () => {
      report();
      watch();
    };
    watch();
    return () => {
      media?.removeEventListener('change', onChange);
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.metaKey || event.ctrlKey || event.altKey) return;
      const key = event.key;
      if (key === 'Escape') {
        event.preventDefault();
        void rpc('tray.hide_popover').catch(() => {});
        return;
      }
      if (key === ' ' || key === 'k' || key === 'K') {
        if (key === ' ' && event.target instanceof HTMLButtonElement) return;
        event.preventDefault();
        void rpc('player.toggle').catch(() => {});
        return;
      }
      if (key === 'ArrowLeft' || key === 'ArrowRight') {
        if (event.target instanceof HTMLElement && event.target.getAttribute('role') === 'slider') {
          return;
        }
        const clock = store.get('player.clock') as PlayerClock | undefined;
        const deck = store.get('player.deck') as PlayerDeck | undefined;
        const dur = deck?.duration ?? 0;
        if (dur <= 0) return;
        event.preventDefault();
        const step = event.shiftKey ? 15 : 5;
        const pos = extrapolatePosition(clock, dur);
        const next = Math.max(0, Math.min(dur, pos + (key === 'ArrowRight' ? step : -step)));
        void rpc('player.seek', { pos: next }).catch(() => {});
        return;
      }
      if (key === 'ArrowUp' || key === 'ArrowDown') {
        event.preventDefault();
        const now = store.get('player.now') as PlayerNow | undefined;
        const step = event.shiftKey ? 1 : 5;
        const current = now?.volume ?? 100;
        const next = Math.max(0, Math.min(100, current + (key === 'ArrowUp' ? step : -step)));
        void rpc('player.set_volume', { volume: next }).catch(() => {});
        return;
      }
      if (key === 'm' || key === 'M') {
        event.preventDefault();
        void rpc('player.toggle_mute').catch(() => {});
      } else if (key === 'n' || key === 'N') {
        event.preventDefault();
        void rpc('player.next').catch(() => {});
      } else if (key === 'p' || key === 'P') {
        event.preventDefault();
        void rpc('player.prev').catch(() => {});
      } else if (key === 's' || key === 'S') {
        event.preventDefault();
        void rpc('player.toggle_shuffle').catch(() => {});
      } else if (key === 'r' || key === 'R') {
        event.preventDefault();
        void rpc('player.toggle_repeat').catch(() => {});
      } else if (key === 'o' || key === 'O') {
        event.preventDefault();
        void rpc('tray.show_window').catch(() => {});
      } else if (key === 'l' || key === 'L') {
        const now = store.get('player.now') as PlayerNow | undefined;
        if (!now?.track || now.track.startsWith('local:track:')) return;
        const react = store.get(`reaction:${now.track}`) as Reaction | undefined;
        event.preventDefault();
        void rpc('library.like', { urn: now.track, on: !(react?.liked ?? false) }).catch(() => {});
      } else if (key === 'd' || key === 'D') {
        const now = store.get('player.now') as PlayerNow | undefined;
        if (!now?.track || now.track.startsWith('local:track:')) return;
        const react = store.get(`reaction:${now.track}`) as Reaction | undefined;
        event.preventDefault();
        if (react?.disliked) {
          void rpc('library.set_disliked', { urn: now.track, on: false }).catch(() => {});
        } else {
          void rpc('library.dislike', { urn: now.track }).catch(() => {});
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
    };
  }, []);

  return (
    <div className="tp" data-ui="tray" onMouseDown={startDrag}>
      <div
        className="dk-chassis"
        style={auraColor ? { ['--aura' as string]: auraColor } : undefined}
      >
        <div className="dk-aura" aria-hidden="true" />
        <ProfileScope id="deck-bezel">
          <DeckBezel />
        </ProfileScope>
        <ProfileScope id="deck-header">
          <DeckHeader />
        </ProfileScope>
        <ProfileScope id="deck-seek">
          <DeckSeek />
        </ProfileScope>
        <div className="dk-rail">
          <ProfileScope id="deck-transport">
            <DeckTransport />
          </ProfileScope>
          <span className="dk-rail-div" aria-hidden="true" />
          <ProfileScope id="deck-volume">
            <DeckVolume />
          </ProfileScope>
        </div>
        <div className="dk-foot">
          <ProfileScope id="deck-upnext">
            <DeckUpNext />
          </ProfileScope>
          <ProfileScope id="deck-reactions">
            <DeckReactions />
          </ProfileScope>
        </div>
      </div>
    </div>
  );
}
