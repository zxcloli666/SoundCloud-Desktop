import assert from 'node:assert/strict';
import test from 'node:test';
import { createUiVite } from './harness.mjs';

test('wave cosmos helpers map drafts, presets, preview args and star normalization', async (t) => {
  const vite = await createUiVite();
  t.after(() => vite.close());
  const mod = await vite.ssrLoadModule('/src/home/cosmos/types.ts');

  const base = mod.draftFromSettings(undefined);
  assert.equal(mod.isDraftDefault(base), true);
  assert.equal(mod.isTabTuned(base, 'core'), false);
  assert.equal(mod.isTabTuned(base, 'sound'), false);
  assert.equal(mod.isTabTuned(base, 'filters'), false);

  const underground = mod.applyBuiltInPreset(base, 'underground');
  assert.equal(underground.discovery, 0.75);
  assert.equal(underground.popularity, 0.15);
  assert.equal(underground.versions, 'originals');
  assert.equal(underground.active_preset, 'underground');
  assert.equal(mod.isDraftDefault(underground), false);
  assert.equal(mod.isTabTuned(underground, 'core'), true);
  assert.equal(mod.isTabTuned(underground, 'filters'), true);

  const nightDrive = mod.applyBuiltInPreset(base, 'night_drive');
  assert.equal(nightDrive.vibe, 'night drive dark bass');
  assert.equal(nightDrive.energy, 0.65);
  assert.equal(nightDrive.mood, 0.25);
  assert.equal(nightDrive.discovery, 0.65);
  assert.equal(mod.isTabTuned(nightDrive, 'sound'), true);

  const focus = mod.applyBuiltInPreset(nightDrive, 'focus');
  assert.equal(focus.vibe, '');
  assert.equal(focus.mood, 0.5);
  assert.equal(focus.energy, 0.25);
  assert.equal(focus.vocals, 'instrumental');
  assert.equal(focus.focus, 0.25);
  assert.equal(focus.versions, 'originals');

  const tuned = {
    ...base,
    vibe: '  dark synthwave bass  ',
    energy: 0.8,
    mood: 0.2,
    focus: 0.3,
    source_balance: 0.75,
    era: 'fresh',
    duration: 'long',
    vocals: 'instrumental',
    exclude_genres: ['pop'],
    exclude_languages: ['es'],
    avoid_tracks: [{ id: '99', title: 'Skip Me', artist: 'B', artwork_url: null }],
    avoid_artists: [{ id: 'artist-x', title: 'Nope', artist: '', artwork_url: null }],
    cluster: 2,
  };

  const patch = mod.toPatchPayload(tuned);
  assert.equal(patch.soundwave_vibe, 'dark synthwave bass');
  assert.equal(patch.soundwave_energy, 0.8);
  assert.equal(patch.soundwave_mood, 0.2);
  assert.equal(patch.soundwave_focus, 0.3);
  assert.equal(patch.soundwave_source_balance, 0.75);
  assert.equal(patch.soundwave_era, 'fresh');
  assert.equal(patch.soundwave_duration, 'long');
  assert.equal(patch.soundwave_vocals, 'instrumental');
  assert.deepEqual(patch.soundwave_exclude_genres, ['pop']);
  assert.deepEqual(patch.soundwave_exclude_languages, ['es']);
  assert.equal(patch.soundwave_avoid_tracks.length, 1);
  assert.equal(patch.soundwave_avoid_artists.length, 1);
  assert.equal(patch.soundwave_cluster, 2);

  const saved = mod.draftToPreset('custom_1', 'My Mix', tuned);
  const restored = mod.applyCustomPreset(saved);
  assert.equal(restored.vibe, 'dark synthwave bass');
  assert.equal(restored.cluster, 2);
  assert.deepEqual(restored.exclude_genres, ['pop']);
  assert.equal(restored.active_preset, 'custom_1');

  const clearedArgs = mod.toPreviewArgs({
    ...underground,
    anchor: 'library',
    cluster: null,
    seed_tracks: [{ id: '123', title: 'T', artist: 'A', artwork_url: null }],
    seed_artists: [{ id: 'uuid-1', title: 'A', artist: '', artwork_url: null }],
  });
  assert.deepEqual(clearedArgs.seed_tracks, []);
  assert.deepEqual(clearedArgs.seed_artists, []);
  assert.equal(clearedArgs.cluster, undefined);
  assert.equal(clearedArgs.clear_cluster, true);

  const customArgs = mod.toPreviewArgs({
    ...tuned,
    anchor: 'custom',
    seed_tracks: [{ id: '123', title: 'T', artist: 'A', artwork_url: null }],
    seed_artists: [{ id: 'uuid-1', title: 'A', artist: '', artwork_url: null }],
  });
  assert.deepEqual(customArgs.seed_tracks, ['123']);
  assert.deepEqual(customArgs.seed_artists, ['uuid-1']);
  assert.deepEqual(customArgs.avoid_tracks, ['99']);
  assert.deepEqual(customArgs.avoid_artists, ['artist-x']);
  assert.equal(customArgs.cluster, 2);
  assert.equal(customArgs.clear_cluster, undefined);
  assert.equal(customArgs.vibe, 'dark synthwave bass');
  assert.equal(customArgs.era, 'fresh');
  assert.equal(customArgs.duration, 'long');
  assert.equal(customArgs.vocals, 'instrumental');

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
        cluster: 1,
      },
    ],
    anchors: [],
    avoid_anchors: [
      { kind: 'track', id: '99', label: 'Skip Me', artwork_url: null, x: null, y: null },
    ],
    clusters: [{ id: 1, label: 'Night Phonk', x: 1.8, y: -0.4, share: 0.42, active: true }],
    vibe_status: 'preparing',
  });
  assert.equal(preview.stars.length, 1);
  assert.equal(preview.stars[0].x, 1);
  assert.equal(preview.stars[0].y, -1);
  assert.equal(preview.stars[0].title, 'Fallback Title');
  assert.equal(preview.stars[0].artist, 'Artist One');
  assert.equal(preview.stars[0].play_count, 9000);
  assert.equal(preview.picked.length, 1);
  assert.equal(preview.avoidAnchors.length, 1);
  assert.equal(preview.clusters.length, 1);
  assert.equal(preview.clusters[0].x, 1);
  assert.equal(preview.clusters[0].label, 'Night Phonk');
  assert.equal(preview.vibeStatus, 'preparing');
});

test('star sculpting helpers enforce cap 5 and move tracks between seed and avoid', async (t) => {
  const vite = await createUiVite();
  t.after(() => vite.close());
  const mod = await vite.ssrLoadModule('/src/home/cosmos/types.ts');

  const mkStar = (id) => ({
    id,
    x: 0.2,
    y: 0.3,
    title: `Track ${id}`,
    artist: 'Artist',
    artwork_url: null,
    familiar: false,
    picked: true,
    play_count: 100,
  });

  let draft = mod.draftFromSettings(undefined);
  draft = mod.addSeedTrack(draft, mkStar('1'));
  assert.equal(draft.anchor, 'custom');
  assert.equal(draft.seed_tracks.length, 1);

  draft = mod.addAvoidTrack(draft, mkStar('1'));
  assert.equal(draft.seed_tracks.length, 0);
  assert.equal(draft.avoid_tracks.length, 1);

  for (let i = 2; i <= 7; i += 1) {
    draft = mod.addAvoidTrack(draft, mkStar(String(i)));
  }
  assert.equal(draft.avoid_tracks.length, mod.MAX_WAVE_SEEDS);
});

test('CosmosSimulation hit-tests clusters and settles smoothly with new tuning axes', async (t) => {
  const vite = await createUiVite();
  t.after(() => vite.close());
  const { CosmosSimulation } = await vite.ssrLoadModule('/src/home/cosmos/cosmosPhysics.ts');
  const { projectAvoids, cosmosMetrics } = await vite.ssrLoadModule(
    '/src/home/cosmos/cosmosProjection.ts',
  );

  const sim = new CosmosSimulation();
  sim.setSize(400, 300);
  sim.setTuning({
    discovery: 0.7,
    popularity: 0.4,
    energy: 0.85,
    mood: 0.2,
    focus: 0.25,
    seedCount: 2,
    loading: false,
  });
  sim.setClusters(
    [{ id: 2, label: 'Dark Bass', x: 0.4, y: -0.2, share: 0.35, active: false }],
    null,
  );
  sim.snapToTargets();
  assert.equal(sim.step(16), false);

  const m = cosmosMetrics(400, 300);
  const cx = m.cx + 0.4 * m.maxR * 0.82;
  const cy = m.cy - 0.2 * m.maxR * 0.82;
  const hit = sim.hitTestCluster(cx, cy);
  assert.equal(hit?.id, 2);
  assert.equal(sim.hitTestCluster(5, 5), null);

  const avoids = projectAvoids(
    [
      { kind: 'track', id: '1', label: 'A', artwork_url: null, x: null, y: null },
      { kind: 'track', id: '2', label: 'B', artwork_url: null, x: 0.5, y: -0.5 },
    ],
    m,
  );
  assert.equal(avoids.length, 2);
  assert.ok(Number.isFinite(avoids[0].sx) && Number.isFinite(avoids[0].sy));
  assert.ok(Math.abs(avoids[1].sx - (m.cx + 0.5 * m.maxR * 0.9)) < 0.01);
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
        if (id === './StationList' || id === '\0wp-station-list') {
          return 'export const StationList = () => null;';
        }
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
