import assert from 'node:assert/strict';
import test from 'node:test';
import { createUiVite } from './harness.mjs';

test('wave cosmos helpers map drafts, presets, preview args and star normalization', async (t) => {
  const vite = await createUiVite();
  t.after(() => vite.close());
  const mod = await vite.ssrLoadModule('/src/home/cosmos/types.ts');

  const base = mod.draftFromSettings(undefined);
  assert.equal(mod.isDraftDefault(base), true);

  const underground = mod.applyBuiltInPreset(base, 'underground');
  assert.equal(underground.discovery, 0.75);
  assert.equal(underground.popularity, 0.15);
  assert.equal(underground.versions, 'originals');
  assert.equal(underground.active_preset, 'underground');
  assert.equal(mod.isDraftDefault(underground), false);

  const patch = mod.toPatchPayload(underground);
  assert.equal(patch.soundwave_versions, 'originals');
  assert.equal(patch.soundwave_no_remixes, true);
  assert.equal(patch.soundwave_active_preset, 'underground');

  const libArgs = mod.toPreviewArgs({
    ...underground,
    anchor: 'library',
    seed_tracks: [{ id: '123', title: 'T', artist: 'A', artwork_url: null }],
    seed_artists: [{ id: 'uuid-1', title: 'A', artist: '', artwork_url: null }],
  });
  assert.deepEqual(libArgs.seed_tracks, []);
  assert.deepEqual(libArgs.seed_artists, []);

  const customArgs = mod.toPreviewArgs({
    ...underground,
    anchor: 'custom',
    seed_tracks: [{ id: '123', title: 'T', artist: 'A', artwork_url: null }],
    seed_artists: [{ id: 'uuid-1', title: 'A', artist: '', artwork_url: null }],
  });
  assert.deepEqual(customArgs.seed_tracks, ['123']);
  assert.deepEqual(customArgs.seed_artists, ['uuid-1']);

  const preview = mod.normalizePreview({
    tracks: [
      {
        id: 42,
        urn: 'soundcloud:tracks:42',
        title: 'Fallback Title',
        artwork_url: 'https://img/a.jpg',
        playback_count: 9000,
        user: { username: 'Artist One', avatar_url: null },
      },
    ],
    stars: [
      {
        id: '42',
        x: 2.5,
        y: -3.2,
        title: '',
        artist: '',
        artwork_url: null,
        familiar: false,
        picked: true,
        play_count: 0,
      },
    ],
    anchors: [],
  });
  assert.equal(preview.stars.length, 1);
  assert.equal(preview.stars[0].x, 1);
  assert.equal(preview.stars[0].y, -1);
  assert.equal(preview.stars[0].title, 'Fallback Title');
  assert.equal(preview.stars[0].artist, 'Artist One');
  assert.equal(preview.stars[0].play_count, 9000);
  assert.equal(preview.picked.length, 1);
});

test('WavePane hides secondary station tabs on Home and shows tune trigger', async (t) => {
  const vite = await createUiVite([
    {
      name: 'wave-pane-cosmos-fixture',
      enforce: 'pre',
      resolveId(id, parent) {
        if (!parent?.endsWith('/home/WavePane.tsx')) return;
        if (id === '../core') return '\0wp-core';
        if (id === '../i18n') return '\0wp-i18n';
        if (id === './StationList') return '\0wp-station-list';
        if (id === '../player/LayoutContextMenu') return '\0wp-ctx';
        if (id === '../ui/chipStrip') return '\0wp-strip';
      },
      load(id) {
        if (id === '\0wp-core') {
          return `
            export const rpc = async () => {};
            export const useSlice = (_k, pick) => pick({ active: 'wave', fetching: false, loading: false, trouble: null, rows: [] });
          `;
        }
        if (id === '\0wp-i18n') return 'export const useT = () => (k) => k;';
        if (id === '\0wp-station-list') return 'export const StationList = () => null;';
        if (id === '\0wp-ctx') return 'export const openLayoutContextMenu = () => {};';
        if (id === '\0wp-strip') return 'export const useChipScroller = () => {};';
      },
    },
  ]);
  t.after(() => vite.close());

  const { WavePane } = await vite.ssrLoadModule('/src/home/WavePane.tsx');
  const React = await import('react');
  const { renderToStaticMarkup } = await import('react-dom/server');

  const html = renderToStaticMarkup(React.createElement(WavePane));
  assert.match(html, /data-ui="wave-pane"/);
  assert.match(html, /data-ui="wave-tune"/);
  assert.doesNotMatch(html, /role="tablist"/);
  assert.doesNotMatch(html, /homeStationSameVibe|homeStationDeeper|homeStationClose/);
});
