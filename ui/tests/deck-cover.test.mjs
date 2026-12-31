import assert from 'node:assert/strict';
import { act, createElement } from 'react';
import test from 'node:test';
import { createUiVite } from './harness.mjs';
import { findElement, installMiniDom, MiniEvent } from './mini-dom.mjs';

const doc = installMiniDom();

function mountRoot() {
  const root = doc.createElement('div');
  doc.body.appendChild(root);
  return root;
}

test('deck cover preserves lyrics toggle on click and opens the active track menu on context menu', async (t) => {
  const calls = [];
  let cover = 'one';
  const vite = await createUiVite([
    {
      name: 'deck-fixture',
      enforce: 'pre',
      resolveId(id, parent) {
        if (parent?.endsWith('/home/DeckCenter.tsx') && id.startsWith('.') && !id.endsWith('.css'))
          return '\0deck-mocks';
      },
      load(id) {
        if (id !== '\0deck-mocks') return;
        return `
        export const state = {};
        export const openTrackMenu = (_, opts) => state.send(opts);
        export const rpc = (...args) => state.send(...args);
        export const useSlice = (_, pick) => pick(state.track());
        export const useMobileUi = () => false;
        export const useQueueNeighborCovers = () => ({ next: null, prev: null });
        export const useArtworkSettle = () => ({ settle: null, startSettle() {}, clearSettle() {} });
        export const artSettleStyles = () => ({ outTransform: '', outOpacity: 1, inTransform: '', inOpacity: 0 });
        export const useT = () => k => k;
        export const imageProxyUrl = raw => raw;
        export const requestOpenMobilePlayer = () => {};
        export const PlayerZone = 'div', navigate = null, CoverFade = 'div', Marquee = 'div',
          MusicNoteIcon = 'i', PlayIcon = 'i', SafeImg = 'img', DeckScene = 'div';
      `;
      },
    },
  ]);
  t.after(() => vite.close());
  const { DeckCover } = await vite.ssrLoadModule('/src/home/DeckCenter.tsx');
  const { state } = await vite.ssrLoadModule('\0deck-mocks');
  state.send = async (...args) => calls.push(args);
  state.track = () => ({ title: 'Song', cover_raw: cover, urn: cover });
  const { createRoot } = await import('react-dom/client');
  const container = mountRoot();
  let root = createRoot(container);
  await act(async () => {
    root.render(createElement(DeckCover));
  });
  const coverButton = () =>
    findElement(container, (element) => element.getAttribute('data-ui') === 'deck-cover');
  const first = coverButton();
  assert.ok(first);
  await act(async () => {
    first.dispatchEvent(new MiniEvent('click', { bubbles: true }));
  });
  assert.deepEqual(calls, [['ui.lyrics_open_panel', { tab: null, right_panel_open: false }]]);
  await act(async () => {
    root.unmount();
  });
  cover = 'two';
  root = createRoot(container);
  await act(async () => {
    root.render(createElement(DeckCover));
  });
  const second = coverButton();
  assert.ok(second);
  const img = findElement(second, (element) => element.tagName === 'IMG');
  assert.equal(img?.getAttribute('src'), 'two');
  await act(async () => {
    second.dispatchEvent(new MiniEvent('contextmenu', { bubbles: true }));
  });
  assert.deepEqual(calls.at(-1), [{ urn: 'two', surface: 'player' }]);
  await act(async () => {
    root.unmount();
  });
  container.remove();
});
