import assert from 'node:assert/strict';
import test from 'node:test';
import { createUiVite } from './harness.mjs';

test('deck cover opens lyrics even after comments and opens the active track menu after a track change', async (t) => {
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
        export const useT = () => k => k;
        export const imageProxyUrl = raw => raw;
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
  const button = () => DeckCover.type().props.children;
  const first = button();
  first.props.onClick();
  assert.deepEqual(calls, [['ui.lyrics_open_panel', { tab: 'lyrics', right_panel_open: true }]]);
  cover = 'two';
  assert.equal(button().props.children.props.src, 'two');
  button().props.onContextMenu({});
  assert.deepEqual(calls.at(-1), [{ urn: 'two', surface: 'player' }]);
});
