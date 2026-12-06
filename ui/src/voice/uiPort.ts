import { useEffect } from 'react';
import { onEvent, rpc } from '../core';
import type {
  SoundSection,
  UiRoute,
  VoiceItemKind,
  VoiceScroll,
  VoiceSoundView,
  VoiceUiAnswer,
  VoiceUiAsk,
  VoiceUiRequest,
} from '../core/gen/rpc';
import * as store from '../core/store';
import { navigate } from '../router';
import { elementByRef, MAIN_SELECTOR, readScreen, rowByNumber } from './uiSnapshot';

const PAGE_SHARE = 0.8;

const ITEM_ROUTES: Record<VoiceItemKind, string> = {
  track: '/track/',
  artist: '/artist/',
  album: '/album/',
  playlist: '/playlist/',
  user: '/user/',
};

function pressRef(target: string): VoiceUiAnswer {
  const el = elementByRef(target);
  if (!el?.isConnected) return { kind: 'fail', reason: 'unknown_ref' };
  el.focus({ preventScroll: true });
  el.click();
  return { kind: 'ok' };
}

function typeRef(target: string, text: string, submit: boolean): VoiceUiAnswer {
  const el = elementByRef(target);
  if (!el?.isConnected || !(el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement)) {
    return { kind: 'fail', reason: 'not_a_field' };
  }
  const proto =
    el instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
  const setter = Object.getOwnPropertyDescriptor(proto, 'value')?.set;
  el.focus({ preventScroll: true });
  setter?.call(el, text);
  el.dispatchEvent(new Event('input', { bubbles: true }));
  if (submit) {
    if (el.form) el.form.requestSubmit();
    else el.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
  }
  return { kind: 'ok' };
}

function scrollPage(to: VoiceScroll): boolean {
  const main = document.querySelector<HTMLElement>(MAIN_SELECTOR);
  if (!main) return false;
  const step = Math.round(main.clientHeight * PAGE_SHARE);
  const top =
    to === 'top'
      ? 0
      : to === 'bottom'
        ? main.scrollHeight
        : main.scrollTop + (to === 'down' ? step : -step);
  main.scrollTo({ top, behavior: 'instant' });
  return true;
}

function playScreenRow(n: number): VoiceUiAnswer {
  const el = rowByNumber(n);
  if (!el?.isConnected) return { kind: 'fail', reason: 'not_on_screen' };
  const title = el.querySelector<HTMLElement>('[data-ui="track-title"]')?.textContent?.trim() || '';
  const urn = el.getAttribute('data-urn') || el.getAttribute('data-voice-track') || '';
  const playBtn = el.querySelector<HTMLElement>('[data-ui="play-button"]');
  (playBtn ?? el).click();
  return { kind: 'play_screen', started: true, title, urn };
}

function soundSectionOf(view: VoiceSoundView | undefined): SoundSection {
  if (view === 'equalizer') return 'eq';
  if (view === 'effects') return 'effects';
  return 'main';
}

async function handleAsk(ask: VoiceUiAsk): Promise<VoiceUiAnswer> {
  switch (ask.kind) {
    case 'screen': {
      const screen = readScreen();
      return screen ? { kind: 'screen', screen } : { kind: 'fail', reason: 'no_page' };
    }
    case 'press':
      return pressRef(ask.ref);
    case 'type':
      return typeRef(ask.ref, ask.text, ask.submit);
    case 'scroll': {
      if (!scrollPage(ask.to)) return { kind: 'fail', reason: 'no_page' };
      const screen = readScreen();
      return screen ? { kind: 'screen', screen } : { kind: 'fail', reason: 'no_page' };
    }
    case 'open_item': {
      const prefix = ITEM_ROUTES[ask.item];
      navigate(`${prefix}${encodeURIComponent(ask.id.trim())}`);
      return { kind: 'ok' };
    }
    case 'play_screen':
      return playScreenRow(ask.n);
    case 'navigate': {
      if (ask.query) {
        await rpc('ui.search_pick_history', { query: ask.query }).catch(() => {});
      }
      if (ask.section) {
        await rpc('ui.set_route', {
          pathname: ask.to,
          settingsSection: ask.section,
        }).catch(() => {});
      }
      navigate(ask.to);
      return { kind: 'ok' };
    }
    case 'open_panel': {
      if (ask.open) {
        await rpc('ui.open_sound_section', { section: soundSectionOf(ask.view) });
      } else {
        await rpc('ui.set_sound_open', { open: false });
      }
      return { kind: 'ok' };
    }
    case 'buttons': {
      const route = store.get('ui.route') as UiRoute | undefined;
      return {
        kind: 'buttons',
        place: route?.page === 'home' ? 'home' : 'bar',
        bar: null,
        home: null,
      };
    }
  }
}

export function useVoiceUiPort(): void {
  useEffect(() => {
    return onEvent('voice.ui', (payload) => {
      const req = payload as VoiceUiRequest | null;
      if (!req?.id || !req.ask) return;
      void handleAsk(req.ask)
        .catch(() => ({ kind: 'fail', reason: 'no_page' }) as VoiceUiAnswer)
        .then((answer) => rpc('voice.ui_answer', { id: req.id, answer }).catch(() => {}));
    });
  }, []);
}
