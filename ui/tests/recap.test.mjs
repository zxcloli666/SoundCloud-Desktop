import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite, uiPath } from './harness.mjs';

let vite;

before(async () => {
  vite = await createUiVite();
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
});

after(async () => {
  await vite.close();
});

const SAMPLE_DATA = {
  year: 2026,
  available_years: [2026, 2025],
  generated_at: '2026-12-14T12:00:00Z',
  window: {
    open: true,
    active_year: 2026,
    server_time: '2026-12-14T12:00:00Z',
    opens_at: '2026-12-01T00:00:00Z',
    closes_at: '2027-01-07T23:59:59Z',
  },
  min_plays_required: 20,
  ready: true,
  twin_visible: true,
  totals: {
    plays: 320,
    listened_ms: 240000000,
    minutes: 4000,
    hours: 66,
    days: 2,
    unique_tracks: 88,
    unique_artists: 26,
    active_days: 112,
    avg_completion_pct: 86,
    likes_added: 42,
    superlikes_added: 3,
    dislikes_added: 2,
    blocked_artists_count: 0,
    top_listener_pct: 2,
    total_desktop_listeners: 420,
    prev_year: {
      year: 2025,
      plays: 240,
      minutes: 3000,
      plays_delta_pct: 33,
      minutes_delta_pct: 33,
    },
  },
  archetype: {
    id: 'night_owl',
    dna_code: 'NO-26-4A9F',
    accent_hue: 222,
    traits: ['midnight_listener', 'loop_devotee'],
  },
  top_tracks: [
    {
      urn: 'soundcloud:tracks:1',
      sc_track_id: '1',
      title: 'Nightcall',
      artist_name: 'Kavinsky',
      artist_urn: 'soundcloud:users:10',
      artwork_url: null,
      duration_ms: 258000,
      plays: 45,
      listened_ms: 12000000,
      avg_completion_pct: 95,
      first_played_at: '2026-01-10T00:00:00Z',
      last_played_at: '2026-12-10T00:00:00Z',
      peak_day: '2026-06-15',
      peak_day_plays: 8,
      highlight: { start_ms: 45000, length_ms: 20000 },
      desktop_share_pct: 12.5,
      desktop_total_plays: 360,
      top_listener_pct: 1,
      track_listeners_count: 140,
      sc_play_count: 900000,
      release_year: 2010,
      genre: 'Synthwave',
      language: 'en',
      is_liked: true,
      is_superliked: true,
      skip_count: 0,
      has_video: true,
      lyric_line: { text: 'there is something inside you', time_ms: 48000, language: 'en' },
    },
    {
      urn: 'soundcloud:tracks:2',
      sc_track_id: '2',
      title: 'Acid Rain',
      artist_name: 'Lorn',
      artist_urn: 'soundcloud:users:11',
      artwork_url: null,
      duration_ms: 220000,
      plays: 31,
      listened_ms: 6800000,
      avg_completion_pct: 92,
      first_played_at: '2026-02-01T00:00:00Z',
      last_played_at: '2026-12-08T00:00:00Z',
      peak_day: '2026-08-10',
      peak_day_plays: 5,
      highlight: { start_ms: 30000, length_ms: 20000 },
      desktop_share_pct: 6.2,
      desktop_total_plays: 500,
      top_listener_pct: 5,
      track_listeners_count: 210,
      sc_play_count: 450000,
      release_year: 2014,
      genre: 'Electronic',
      language: 'en',
      is_liked: true,
      is_superliked: false,
      skip_count: 0,
      has_video: false,
      lyric_line: null,
    },
  ],
  top_artists: [
    {
      artist_key: 'soundcloud:users:10',
      canonical_id: null,
      artist_urn: 'soundcloud:users:10',
      name: 'Kavinsky',
      avatar_url: null,
      plays: 95,
      listened_ms: 25000000,
      unique_tracks: 7,
      share_of_plays_pct: 29.7,
      first_played_at: '2026-01-10T00:00:00Z',
      longest_streak_days: 9,
      country: 'FR',
      monthly_listeners: 420000,
      top_listener_pct: 0.5,
      artist_listeners_count: 380,
      top_track_urn: 'soundcloud:tracks:1',
      top_track_title: 'Nightcall',
      top_track_artwork_url: null,
      top_track_highlight: { start_ms: 45000, length_ms: 20000 },
    },
    {
      artist_key: 'soundcloud:users:11',
      canonical_id: null,
      artist_urn: 'soundcloud:users:11',
      name: 'Lorn',
      avatar_url: null,
      plays: 64,
      listened_ms: 14000000,
      unique_tracks: 5,
      share_of_plays_pct: 20.0,
      first_played_at: '2026-02-01T00:00:00Z',
      longest_streak_days: 6,
      country: 'US',
      monthly_listeners: 310000,
      top_listener_pct: 3,
      artist_listeners_count: 240,
      top_track_urn: 'soundcloud:tracks:2',
      top_track_title: 'Acid Rain',
      top_track_artwork_url: null,
      top_track_highlight: { start_ms: 30000, length_ms: 20000 },
    },
  ],
  insights: {
    drop_trap: {
      track: {
        urn: 'soundcloud:tracks:1',
        sc_track_id: '1',
        title: 'Nightcall',
        artist_name: 'Kavinsky',
        artist_urn: 'soundcloud:users:10',
        artwork_url: null,
        duration_ms: 258000,
        highlight: { start_ms: 45000, length_ms: 20000 },
      },
      moment_ms: 55000,
      rewinds_count: 14,
    },
    repeat_streak: {
      track: {
        urn: 'soundcloud:tracks:1',
        sc_track_id: '1',
        title: 'Nightcall',
        artist_name: 'Kavinsky',
        artist_urn: 'soundcloud:users:10',
        artwork_url: null,
        duration_ms: 258000,
        highlight: { start_ms: 45000, length_ms: 20000 },
      },
      count: 7,
      date: '2026-10-14',
    },
    superlike_anthem: {
      track: {
        urn: 'soundcloud:tracks:1',
        sc_track_id: '1',
        title: 'Nightcall',
        artist_name: 'Kavinsky',
        artist_urn: 'soundcloud:users:10',
        artwork_url: null,
        duration_ms: 258000,
        highlight: { start_ms: 45000, length_ms: 20000 },
      },
      plays: 45,
    },
    desktop_crown: {
      track: {
        urn: 'soundcloud:tracks:1',
        sc_track_id: '1',
        title: 'Nightcall',
        artist_name: 'Kavinsky',
        artist_urn: 'soundcloud:users:10',
        artwork_url: null,
        duration_ms: 258000,
        highlight: null,
      },
      user_plays: 45,
      total_desktop_plays: 360,
      share_pct: 12.5,
      is_sole_listener: false,
    },
    secret_obsession: null,
    untouchable_track: null,
    love_at_first_play: null,
    skip_reflex: null,
    longest_marathon: null,
    binge_day: null,
    record_day: { date: '2026-06-15', plays: 30, minutes: 120, top_track: null },
    longest_streak: { days: 14, start_date: '2026-06-01', end_date: '2026-06-14' },
    first_track_of_year: {
      played_at: '2026-01-01',
      track: {
        urn: 'soundcloud:tracks:2',
        sc_track_id: '2',
        title: 'Acid Rain',
        artist_name: 'Lorn',
        artist_urn: 'soundcloud:users:11',
        artwork_url: null,
        duration_ms: 220000,
        highlight: { start_ms: 30000, length_ms: 20000 },
      },
    },
    last_track_of_year: null,
    underground: {
      underground_score_pct: 68,
      rarest_gem: {
        track: {
          urn: 'soundcloud:tracks:2',
          sc_track_id: '2',
          title: 'Acid Rain',
          artist_name: 'Lorn',
          artist_urn: 'soundcloud:users:11',
          artwork_url: null,
          duration_ms: 220000,
          highlight: { start_ms: 30000, length_ms: 20000 },
        },
        plays: 31,
        sc_play_count: 18400,
        artist_monthly_listeners: 310000,
      },
    },
    time_machine: {
      median_release_year: 2016,
      music_age_years: 10,
      oldest_track: {
        release_year: 2010,
        track: {
          urn: 'soundcloud:tracks:1',
          sc_track_id: '1',
          title: 'Nightcall',
          artist_name: 'Kavinsky',
          artist_urn: 'soundcloud:users:10',
          artwork_url: null,
          duration_ms: 258000,
          highlight: { start_ms: 45000, length_ms: 20000 },
        },
      },
      newest_track: null,
      decades: [{ decade: 2010, plays: 180, share_pct: 60 }],
    },
    geography: {
      countries_count: 4,
      languages_count: 3,
      top_countries: [{ code: 'FR', plays: 95, share_pct: 40, top_artist_name: 'Kavinsky' }],
      top_languages: [{ code: 'en', plays: 200, share_pct: 70 }],
    },
    contrast_3am_vs_day: {
      night_share_pct: 42,
      day_share_pct: 58,
      night_track: {
        urn: 'soundcloud:tracks:2',
        sc_track_id: '2',
        title: 'Acid Rain',
        artist_name: 'Lorn',
        artist_urn: 'soundcloud:users:11',
        artwork_url: null,
        duration_ms: 220000,
        highlight: { start_ms: 30000, length_ms: 20000 },
      },
      day_track: {
        urn: 'soundcloud:tracks:1',
        sc_track_id: '1',
        title: 'Nightcall',
        artist_name: 'Kavinsky',
        artist_urn: 'soundcloud:users:10',
        artwork_url: null,
        duration_ms: 258000,
        highlight: { start_ms: 45000, length_ms: 20000 },
      },
      night_genre: 'Dark Ambient',
      day_genre: 'Synthwave',
    },
  },
  rhythm: {
    listener_kind: 'night',
    kind_share_pct: 44,
    peak_weekday: 5,
    peak_hour: 22,
    by_hour: new Array(24).fill(1),
    by_weekday: new Array(7).fill(2),
    heatmap_7x24: new Array(168).fill(1),
  },
  eras: [
    {
      month: 6,
      plays: 45,
      minutes: 200,
      top_track: null,
      top_artist_name: 'Kavinsky',
      top_genre: 'Synthwave',
      mood_tag: 'midnight_drive',
      drift_from_prev: null,
    },
  ],
  calendar: [
    {
      date: '2026-06-15',
      plays: 12,
      minutes: 48,
      top_track_urn: 'soundcloud:tracks:1',
      top_track_title: 'Nightcall',
      top_track_artist: 'Kavinsky',
    },
  ],
  sonic: {
    diversity_score: 68,
    mert_coverage_count: 18,
    axes: [{ id: 'energy', value: 74, source: 'mert' }],
    galaxy: [
      {
        urn: 'soundcloud:tracks:1',
        sc_track_id: '1',
        title: 'Nightcall',
        artist_name: 'Kavinsky',
        artwork_url: null,
        x: 0.2,
        y: -0.3,
        cluster_id: 0,
        plays: 45,
        highlight: { start_ms: 45000, length_ms: 20000 },
      },
    ],
    clusters: [],
    opposites: null,
    pivot_month: null,
  },
  sound_twin: {
    kind: 'listener',
    similarity_pct: 91,
    is_revealed: true,
    self_visible: true,
    name: 'NightTwin',
    urn: 'soundcloud:users:999',
    avatar_url: null,
    subtitle_key: 'twinListenerRevealed',
    clue_city: 'Berlin',
    clue_country: 'DE',
    shared_genre: 'Synthwave',
    shared_artist_name: 'Kavinsky',
    shared_tracks_count: 14,
    cluster_size: 9,
    twin_hours: 142,
    twin_plays: 1840,
    twin_peak_hour: 2,
    twin_rhythm_key: 'nightOwl',
    twin_desktop_since_year: 2024,
    twin_platform: 'macOS',
    twin_aura_hex: '#7c3aed',
    shared_tracks: [
      {
        urn: 'soundcloud:tracks:1',
        sc_track_id: '1',
        title: 'Nightcall',
        artist_name: 'Kavinsky',
        artist_urn: 'soundcloud:users:10',
        artwork_url: null,
        duration_ms: 258000,
        highlight: { start_ms: 45000, length_ms: 20000 },
        plays: 19,
      },
    ],
    gift_tracks: [
      {
        urn: 'soundcloud:tracks:2',
        sc_track_id: '2',
        title: 'Acid Rain',
        artist_name: 'Lorn',
        artist_urn: 'soundcloud:users:11',
        artwork_url: null,
        duration_ms: 220000,
        highlight: { start_ms: 30000, length_ms: 20000 },
        plays: 47,
      },
    ],
  },
  quiz: {
    top_track_choices: [
      {
        urn: 'soundcloud:tracks:1',
        title: 'Nightcall',
        artist_name: 'Kavinsky',
        artwork_url: null,
      },
      { urn: 'soundcloud:tracks:2', title: 'Acid Rain', artist_name: 'Lorn', artwork_url: null },
    ],
    correct_track_urn: 'soundcloud:tracks:1',
    top_artist_choices: [
      { artist_key: 'soundcloud:users:10', name: 'Kavinsky', avatar_url: null },
      { artist_key: 'soundcloud:users:11', name: 'Lorn', avatar_url: null },
    ],
    correct_artist_key: 'soundcloud:users:10',
  },
  badges: [{ id: 'night_owl', tier: 'gold', value: '44%' }],
};

test('all 10 Recap locale modules share identical keys and placeholders', async () => {
  const langs = ['en', 'ru', 'es', 'fr', 'pt', 'tr', 'ko', 'uk', 'de', 'ar', 'zh'];
  const exportsByLang = {};
  for (const lang of langs) {
    const mod = await vite.ssrLoadModule(`/src/i18n/locales/recap/${lang}.ts`);
    const dict = Object.values(mod)[0];
    exportsByLang[lang] = dict;
  }
  const baseKeys = Object.keys(exportsByLang.en).sort();
  assert.ok(baseKeys.length >= 150);
  const placeholders = (str) => [...String(str).matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

  const forbiddenDashes = new RegExp(`[${String.fromCharCode(0x2013, 0x2014)}]`);
  for (const lang of langs) {
    for (const key of baseKeys) {
      const val = String(exportsByLang[lang][key]);
      assert.doesNotMatch(val, forbiddenDashes, `long dash forbidden in ${lang}.${key}`);
    }
  }
  for (const lang of langs.slice(1)) {
    const keys = Object.keys(exportsByLang[lang]).sort();
    assert.deepEqual(keys, baseKeys, `key mismatch in ${lang}`);
    for (const key of baseKeys) {
      assert.deepEqual(
        placeholders(exportsByLang[lang][key]),
        placeholders(exportsByLang.en[key]),
        `placeholder mismatch for ${lang}.${key}`,
      );
    }
  }
});

test('Recap states, Story, Explorer, and Studio render cleanly without errors', async () => {
  const { ClosedWindowPoster, InsufficientPlaysView } = await vite.ssrLoadModule(
    '/src/recap/RecapStates.tsx',
  );
  const { RecapStory } = await vite.ssrLoadModule('/src/recap/story/RecapStory.tsx');
  const { RecapExplorer } = await vite.ssrLoadModule('/src/recap/explorer/RecapExplorer.tsx');
  const { RecapStudio } = await vite.ssrLoadModule('/src/recap/studio/RecapStudio.tsx');

  const closedHtml = renderToStaticMarkup(
    createElement(ClosedWindowPoster, {
      windowStatus: {
        open: false,
        active_year: null,
        server_time: '2026-06-15T12:00:00Z',
        opens_at: '2026-12-01T00:00:00Z',
        closes_at: '2027-01-07T23:59:59Z',
      },
    }),
  );
  assert.match(closedHtml, /data-ui="recap-closed"/);
  assert.match(closedHtml, /2026/);

  const insuffHtml = renderToStaticMarkup(
    createElement(InsufficientPlaysView, { year: 2026, plays: 9, required: 20 }),
  );
  assert.match(insuffHtml, /data-ui="recap-insufficient"/);
  assert.match(insuffHtml, /\/ 20/);

  const allActs = [
    'opening',
    'time_and_scale',
    'quiz_artist',
    'top_artist',
    'top_artists',
    'quiz_track',
    'top_track',
    'top_tracks',
    'signature_moment',
    'night_vs_day',
    'sound_twin',
    'taste_coords',
    'archetype_finale',
  ];
  for (let i = 0; i < allActs.length; i += 1) {
    const storyHtml = renderToStaticMarkup(
      createElement(RecapStory, {
        data: SAMPLE_DATA,
        acts: allActs,
        index: i,
        held: false,
        muted: false,
        quizState: { track_pick: null, artist_pick: null },
        activeTrack: {
          urn: 'soundcloud:tracks:1',
          title: 'Nightcall',
          artistName: 'Kavinsky',
          artworkUrl: null,
        },
        isAudioPlaying: true,
        onPreview: () => {},
      }),
    );
    assert.match(storyHtml, /data-ui="recap-story"/);
    assert.match(storyHtml, /data-ui="recap-soundtrack"/);
    assert.match(storyHtml, /class="rc-act /, `act ${allActs[i]} rendered empty`);
    if (allActs[i] === 'sound_twin') {
      assert.match(storyHtml, /data-ui="recap-twin-toggle"/);
      assert.match(storyHtml, /NightTwin/);
      assert.match(storyHtml, /142h in 2026/);
      assert.match(storyHtml, /47× by twin/);
      assert.match(storyHtml, /aria-pressed="true"/);
      assert.match(storyHtml, /--rc-twin-aura:#7c3aed/);

      const anonData = {
        ...SAMPLE_DATA,
        twin_visible: false,
        sound_twin: {
          ...SAMPLE_DATA.sound_twin,
          is_revealed: false,
          self_visible: false,
          name: '',
          urn: null,
          avatar_url: null,
          subtitle_key: 'twinListener',
        },
      };
      const anonHtml = renderToStaticMarkup(
        createElement(RecapStory, {
          data: anonData,
          acts: allActs,
          index: i,
          held: false,
          muted: false,
          quizState: { track_pick: null, artist_pick: null },
          activeTrack: null,
          isAudioPlaying: false,
          onPreview: () => {},
        }),
      );
      assert.match(anonHtml, /rc-twin-orb/);
      assert.match(anonHtml, /Anonymous sound twin/);
      assert.match(anonHtml, /aria-pressed="false"/);
      assert.doesNotMatch(anonHtml, /NightTwin/);
    }
  }

  for (const tab of ['galaxy', 'timeline', 'charts']) {
    const expHtml = renderToStaticMarkup(
      createElement(RecapExplorer, {
        data: SAMPLE_DATA,
        tab,
        onPreview: () => {},
      }),
    );
    assert.match(expHtml, /data-ui="recap-explorer"/);
  }

  const studioHtml = renderToStaticMarkup(
    createElement(RecapStudio, {
      data: SAMPLE_DATA,
      template: 'passport',
      aspect: 'story9x16',
      shareText: 'Recap 2026',
      shareCopied: false,
      shareSaved: false,
    }),
  );
  assert.match(studioHtml, /data-ui="recap-studio"/);
});

test('Recap header drops the year Recap title', async () => {
  const { RecapHeader } = await vite.ssrLoadModule('/src/recap/RecapHeader.tsx');
  const single = renderToStaticMarkup(
    createElement(RecapHeader, {
      year: 2026,
      availableYears: [2026],
      mode: 'story',
      muted: false,
      hasData: true,
    }),
  );
  assert.doesNotMatch(single, /2026 Recap/);
  assert.doesNotMatch(single, /rc-year-pill/);

  const multiple = renderToStaticMarkup(
    createElement(RecapHeader, {
      year: 2026,
      availableYears: [2026, 2025],
      mode: 'explorer',
      muted: false,
      hasData: true,
    }),
  );
  assert.doesNotMatch(multiple, /2026 Recap/);
  assert.match(multiple, /rc-year-pill__label">2026</);
});

test('Recap mobile layout contains pills and fits cards in the phone width', () => {
  const galaxyCss = readFileSync(uiPath('src/recap/explorer/recap-galaxy.css'), 'utf8');
  const tabs = galaxyCss.match(/\.rc-explorer__tabs\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(tabs, /flex-wrap:\s*nowrap\s*;/);
  assert.match(tabs, /overflow-x:\s*auto\s*;/);
  const chips = galaxyCss.match(/\.rc-galaxy-chips\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(chips, /flex-wrap:\s*nowrap\s*;/);
  assert.match(chips, /overflow-x:\s*auto\s*;/);
  assert.match(galaxyCss, /\.rc-explorer__tabs > \*\s*\{[^}]*flex:\s*0 0 auto/);
  assert.match(galaxyCss, /\.rc-galaxy-chips > \*\s*\{[^}]*flex:\s*0 0 auto/);

  const erasCss = readFileSync(uiPath('src/recap/explorer/recap-eras.css'), 'utf8');
  const narrow = erasCss.match(/@media \(max-width: 1040px\)\s*\{([\s\S]*?)\n\}/)?.[1] ?? '';
  assert.match(narrow, /grid-template-columns:\s*minmax\(0,\s*1fr\)/);

  const studioCss = readFileSync(uiPath('src/recap/studio/RecapStudio.css'), 'utf8');
  const aspects = studioCss.match(/\.rc-studio__aspects\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(aspects, /flex-wrap:\s*nowrap\s*;/);
  assert.match(aspects, /overflow-x:\s*auto\s*;/);
  assert.match(
    studioCss,
    /html\[data-mobile\]\s+\.rc-studio\s*\{[^}]*grid-template-columns:\s*minmax\(0,\s*1fr\)/s,
  );
  assert.match(
    studioCss,
    /html\[data-mobile\]\s+\.rc-studio__pedestal--portrait4x5\s*\{[^}]*width:\s*min\(100%/s,
  );
});

test('Recap CSS respects reduced motion', () => {
  const baseCss = readFileSync(uiPath('src/recap/Recap.css'), 'utf8');
  const storyCss = readFileSync(uiPath('src/recap/story/RecapStory.css'), 'utf8');
  assert.match(baseCss, /prefers-reduced-motion/);
  assert.match(storyCss, /prefers-reduced-motion/);
  assert.match(storyCss, /\[data-reduce-motion\]/);
});

test('every rc-* class used in Recap TSX is defined in Recap CSS', () => {
  const walk = (dir, ext, out = []) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const full = join(dir, entry.name);
      if (entry.isDirectory()) walk(full, ext, out);
      else if (entry.name.endsWith(ext)) out.push(full);
    }
    return out;
  };
  const root = uiPath('src/recap');
  const defined = new Set();
  for (const file of walk(root, '.css')) {
    const css = readFileSync(file, 'utf8');
    for (const m of css.matchAll(/\.(rc-[a-zA-Z0-9_-]+)/g)) {
      defined.add(m[1]);
    }
  }
  const missing = [];
  for (const file of walk(root, '.tsx')) {
    const src = readFileSync(file, 'utf8');
    for (const m of src.matchAll(/(?<![a-zA-Z0-9_-])(rc-[a-zA-Z0-9_-]+)(?![a-zA-Z0-9_-])/g)) {
      const cls = m[1];
      if (cls.endsWith('--') || cls === 'rc-accent' || cls === 'rc-secondary') continue;
      if (!defined.has(cls)) {
        missing.push(`${cls} (${file.replace(root, 'src/recap')})`);
      }
    }
  }
  assert.deepEqual(missing, [], `undefined Recap CSS classes: ${missing.join(', ')}`);
});

test('formatTopPct preserves thousandths, hundredths, tenths, and whole percents', async () => {
  const { formatTopPct } = await vite.ssrLoadModule('/src/recap/types.ts');
  assert.equal(formatTopPct(0.001), '0.001');
  assert.equal(formatTopPct(0.002), '0.002');
  assert.equal(formatTopPct(0.005), '0.005');
  assert.equal(formatTopPct(0.01), '0.01');
  assert.equal(formatTopPct(0.02), '0.02');
  assert.equal(formatTopPct(0.05), '0.05');
  assert.equal(formatTopPct(0.1), '0.1');
  assert.equal(formatTopPct(0.5), '0.5');
  assert.equal(formatTopPct(2), '2');
  assert.equal(formatTopPct(15), '15');
});
