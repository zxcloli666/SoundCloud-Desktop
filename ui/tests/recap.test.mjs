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
  availableYears: [2026, 2025],
  generatedAt: '2026-12-14T12:00:00Z',
  window: {
    open: true,
    activeYear: 2026,
    serverTime: '2026-12-14T12:00:00Z',
    opensAt: '2026-12-01T00:00:00Z',
    closesAt: '2027-01-07T23:59:59Z',
  },
  minPlaysRequired: 20,
  ready: true,
  twinVisible: true,
  totals: {
    plays: 320,
    listenedMs: 240000000,
    minutes: 4000,
    hours: 66,
    days: 2,
    uniqueTracks: 88,
    uniqueArtists: 26,
    activeDays: 112,
    avgCompletionPct: 86,
    likesAdded: 42,
    superlikesAdded: 3,
    dislikesAdded: 2,
    blockedArtistsCount: 0,
    topListenerPct: 2,
    totalDesktopListeners: 420,
    prevYear: { year: 2025, plays: 240, minutes: 3000, playsDeltaPct: 33, minutesDeltaPct: 33 },
  },
  archetype: {
    id: 'night_owl',
    dnaCode: 'NO-26-4A9F',
    accentHue: 222,
    traits: ['midnight_listener', 'loop_devotee'],
  },
  topTracks: [
    {
      urn: 'soundcloud:tracks:1',
      scTrackId: '1',
      title: 'Nightcall',
      artistName: 'Kavinsky',
      artistUrn: 'soundcloud:users:10',
      artworkUrl: null,
      durationMs: 258000,
      plays: 45,
      listenedMs: 12000000,
      avgCompletionPct: 95,
      firstPlayedAt: '2026-01-10T00:00:00Z',
      lastPlayedAt: '2026-12-10T00:00:00Z',
      peakDay: '2026-06-15',
      peakDayPlays: 8,
      highlight: { startMs: 45000, lengthMs: 20000 },
      desktopSharePct: 12.5,
      desktopTotalPlays: 360,
      topListenerPct: 1,
      trackListenersCount: 140,
      scPlayCount: 900000,
      releaseYear: 2010,
      genre: 'Synthwave',
      language: 'en',
      isLiked: true,
      isSuperliked: true,
      skipCount: 0,
      hasVideo: true,
      lyricLine: { text: 'there is something inside you', timeMs: 48000, language: 'en' },
    },
    {
      urn: 'soundcloud:tracks:2',
      scTrackId: '2',
      title: 'Acid Rain',
      artistName: 'Lorn',
      artistUrn: 'soundcloud:users:11',
      artworkUrl: null,
      durationMs: 220000,
      plays: 31,
      listenedMs: 6800000,
      avgCompletionPct: 92,
      firstPlayedAt: '2026-02-01T00:00:00Z',
      lastPlayedAt: '2026-12-08T00:00:00Z',
      peakDay: '2026-08-10',
      peakDayPlays: 5,
      highlight: { startMs: 30000, lengthMs: 20000 },
      desktopSharePct: 6.2,
      desktopTotalPlays: 500,
      topListenerPct: 5,
      trackListenersCount: 210,
      scPlayCount: 450000,
      releaseYear: 2014,
      genre: 'Electronic',
      language: 'en',
      isLiked: true,
      isSuperliked: false,
      skipCount: 0,
      hasVideo: false,
      lyricLine: null,
    },
  ],
  topArtists: [
    {
      artistKey: 'soundcloud:users:10',
      canonicalId: null,
      artistUrn: 'soundcloud:users:10',
      name: 'Kavinsky',
      avatarUrl: null,
      plays: 95,
      listenedMs: 25000000,
      uniqueTracks: 7,
      shareOfPlaysPct: 29.7,
      firstPlayedAt: '2026-01-10T00:00:00Z',
      longestStreakDays: 9,
      country: 'FR',
      monthlyListeners: 420000,
      topListenerPct: 0.5,
      artistListenersCount: 380,
      topTrackUrn: 'soundcloud:tracks:1',
      topTrackTitle: 'Nightcall',
      topTrackArtworkUrl: null,
      topTrackHighlight: { startMs: 45000, lengthMs: 20000 },
    },
    {
      artistKey: 'soundcloud:users:11',
      canonicalId: null,
      artistUrn: 'soundcloud:users:11',
      name: 'Lorn',
      avatarUrl: null,
      plays: 64,
      listenedMs: 14000000,
      uniqueTracks: 5,
      shareOfPlaysPct: 20.0,
      firstPlayedAt: '2026-02-01T00:00:00Z',
      longestStreakDays: 6,
      country: 'US',
      monthlyListeners: 310000,
      topListenerPct: 3,
      artistListenersCount: 240,
      topTrackUrn: 'soundcloud:tracks:2',
      topTrackTitle: 'Acid Rain',
      topTrackArtworkUrl: null,
      topTrackHighlight: { startMs: 30000, lengthMs: 20000 },
    },
  ],
  insights: {
    dropTrap: {
      track: {
        urn: 'soundcloud:tracks:1',
        scTrackId: '1',
        title: 'Nightcall',
        artistName: 'Kavinsky',
        artistUrn: 'soundcloud:users:10',
        artworkUrl: null,
        durationMs: 258000,
        highlight: { startMs: 45000, lengthMs: 20000 },
      },
      momentMs: 55000,
      rewindsCount: 14,
    },
    repeatStreak: {
      track: {
        urn: 'soundcloud:tracks:1',
        scTrackId: '1',
        title: 'Nightcall',
        artistName: 'Kavinsky',
        artistUrn: 'soundcloud:users:10',
        artworkUrl: null,
        durationMs: 258000,
        highlight: { startMs: 45000, lengthMs: 20000 },
      },
      count: 7,
      date: '2026-10-14',
    },
    superlikeAnthem: {
      track: {
        urn: 'soundcloud:tracks:1',
        scTrackId: '1',
        title: 'Nightcall',
        artistName: 'Kavinsky',
        artistUrn: 'soundcloud:users:10',
        artworkUrl: null,
        durationMs: 258000,
        highlight: { startMs: 45000, lengthMs: 20000 },
      },
      plays: 45,
    },
    desktopCrown: {
      track: {
        urn: 'soundcloud:tracks:1',
        scTrackId: '1',
        title: 'Nightcall',
        artistName: 'Kavinsky',
        artistUrn: 'soundcloud:users:10',
        artworkUrl: null,
        durationMs: 258000,
        highlight: null,
      },
      userPlays: 45,
      totalDesktopPlays: 360,
      sharePct: 12.5,
      isSoleListener: false,
    },
    secretObsession: null,
    untouchableTrack: null,
    loveAtFirstPlay: null,
    skipReflex: null,
    longestMarathon: null,
    bingeDay: null,
    recordDay: { date: '2026-06-15', plays: 30, minutes: 120, topTrack: null },
    longestStreak: { days: 14, startDate: '2026-06-01', endDate: '2026-06-14' },
    firstTrackOfYear: {
      playedAt: '2026-01-01',
      track: {
        urn: 'soundcloud:tracks:2',
        scTrackId: '2',
        title: 'Acid Rain',
        artistName: 'Lorn',
        artistUrn: 'soundcloud:users:11',
        artworkUrl: null,
        durationMs: 220000,
        highlight: { startMs: 30000, lengthMs: 20000 },
      },
    },
    lastTrackOfYear: null,
    underground: {
      undergroundScorePct: 68,
      rarestGem: {
        track: {
          urn: 'soundcloud:tracks:2',
          scTrackId: '2',
          title: 'Acid Rain',
          artistName: 'Lorn',
          artistUrn: 'soundcloud:users:11',
          artworkUrl: null,
          durationMs: 220000,
          highlight: { startMs: 30000, lengthMs: 20000 },
        },
        plays: 31,
        scPlayCount: 18400,
        artistMonthlyListeners: 310000,
      },
    },
    timeMachine: {
      medianReleaseYear: 2016,
      musicAgeYears: 10,
      oldestTrack: {
        releaseYear: 2010,
        track: {
          urn: 'soundcloud:tracks:1',
          scTrackId: '1',
          title: 'Nightcall',
          artistName: 'Kavinsky',
          artistUrn: 'soundcloud:users:10',
          artworkUrl: null,
          durationMs: 258000,
          highlight: { startMs: 45000, lengthMs: 20000 },
        },
      },
      newestTrack: null,
      decades: [{ decade: 2010, plays: 180, sharePct: 60 }],
    },
    geography: {
      countriesCount: 4,
      languagesCount: 3,
      topCountries: [{ code: 'FR', plays: 95, sharePct: 40, topArtistName: 'Kavinsky' }],
      topLanguages: [{ code: 'en', plays: 200, sharePct: 70 }],
    },
    contrast3amVsDay: {
      nightSharePct: 42,
      daySharePct: 58,
      nightTrack: {
        urn: 'soundcloud:tracks:2',
        scTrackId: '2',
        title: 'Acid Rain',
        artistName: 'Lorn',
        artistUrn: 'soundcloud:users:11',
        artworkUrl: null,
        durationMs: 220000,
        highlight: { startMs: 30000, lengthMs: 20000 },
      },
      dayTrack: {
        urn: 'soundcloud:tracks:1',
        scTrackId: '1',
        title: 'Nightcall',
        artistName: 'Kavinsky',
        artistUrn: 'soundcloud:users:10',
        artworkUrl: null,
        durationMs: 258000,
        highlight: { startMs: 45000, lengthMs: 20000 },
      },
      nightGenre: 'Dark Ambient',
      dayGenre: 'Synthwave',
    },
  },
  rhythm: {
    listenerKind: 'night',
    kindSharePct: 44,
    peakWeekday: 5,
    peakHour: 22,
    byHour: new Array(24).fill(1),
    byWeekday: new Array(7).fill(2),
    heatmap7x24: new Array(168).fill(1),
  },
  eras: [
    {
      month: 6,
      plays: 45,
      minutes: 200,
      topTrack: null,
      topArtistName: 'Kavinsky',
      topGenre: 'Synthwave',
      moodTag: 'midnight_drive',
      driftFromPrev: null,
    },
  ],
  calendar: [
    {
      date: '2026-06-15',
      plays: 12,
      minutes: 48,
      topTrackUrn: 'soundcloud:tracks:1',
      topTrackTitle: 'Nightcall',
      topTrackArtist: 'Kavinsky',
    },
  ],
  sonic: {
    diversityScore: 68,
    mertCoverageCount: 18,
    axes: [{ id: 'energy', value: 74, source: 'mert' }],
    galaxy: [
      {
        urn: 'soundcloud:tracks:1',
        scTrackId: '1',
        title: 'Nightcall',
        artistName: 'Kavinsky',
        artworkUrl: null,
        x: 0.2,
        y: -0.3,
        clusterId: 0,
        plays: 45,
        highlight: { startMs: 45000, lengthMs: 20000 },
      },
    ],
    clusters: [],
    opposites: null,
    pivotMonth: null,
  },
  soundTwin: {
    kind: 'listener',
    similarityPct: 91,
    isRevealed: true,
    selfVisible: true,
    name: 'NightTwin',
    urn: 'soundcloud:users:999',
    avatarUrl: null,
    subtitleKey: 'twinListenerRevealed',
    clueCity: 'Berlin',
    clueCountry: 'DE',
    sharedGenre: 'Synthwave',
    sharedArtistName: 'Kavinsky',
    sharedTracksCount: 14,
    clusterSize: 9,
    twinHours: 142,
    twinPlays: 1840,
    twinPeakHour: 2,
    twinRhythmKey: 'nightOwl',
    twinDesktopSinceYear: 2024,
    twinPlatform: 'macOS',
    twinAuraHex: '#7c3aed',
    sharedTracks: [
      {
        urn: 'soundcloud:tracks:1',
        scTrackId: '1',
        title: 'Nightcall',
        artistName: 'Kavinsky',
        artistUrn: 'soundcloud:users:10',
        artworkUrl: null,
        durationMs: 258000,
        highlight: { startMs: 45000, lengthMs: 20000 },
        plays: 19,
      },
    ],
    giftTracks: [
      {
        urn: 'soundcloud:tracks:2',
        scTrackId: '2',
        title: 'Acid Rain',
        artistName: 'Lorn',
        artistUrn: 'soundcloud:users:11',
        artworkUrl: null,
        durationMs: 220000,
        highlight: { startMs: 30000, lengthMs: 20000 },
        plays: 47,
      },
    ],
  },
  quiz: {
    topTrackChoices: [
      { urn: 'soundcloud:tracks:1', title: 'Nightcall', artistName: 'Kavinsky', artworkUrl: null },
      { urn: 'soundcloud:tracks:2', title: 'Acid Rain', artistName: 'Lorn', artworkUrl: null },
    ],
    correctTrackUrn: 'soundcloud:tracks:1',
    topArtistChoices: [
      { artistKey: 'soundcloud:users:10', name: 'Kavinsky', avatarUrl: null },
      { artistKey: 'soundcloud:users:11', name: 'Lorn', avatarUrl: null },
    ],
    correctArtistKey: 'soundcloud:users:10',
  },
  badges: [{ id: 'night_owl', tier: 'gold', value: '44%' }],
};

test('all 10 Recap locale modules share identical keys and placeholders', async () => {
  const langs = ['en', 'ru', 'es', 'fr', 'pt', 'tr', 'ko', 'uk', 'de', 'ar'];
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
        activeYear: null,
        serverTime: '2026-06-15T12:00:00Z',
        opensAt: '2026-12-01T00:00:00Z',
        closesAt: '2027-01-07T23:59:59Z',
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
    'timeAndScale',
    'quizArtist',
    'topArtist',
    'topArtists',
    'quizTrack',
    'topTrack',
    'topTracks',
    'signatureMoment',
    'nightVsDay',
    'soundTwin',
    'tasteCoords',
    'archetypeFinale',
  ];
  for (let i = 0; i < allActs.length; i += 1) {
    const storyHtml = renderToStaticMarkup(
      createElement(RecapStory, {
        data: SAMPLE_DATA,
        acts: allActs,
        index: i,
        held: false,
        muted: false,
        quizState: { trackPick: null, artistPick: null },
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
    if (allActs[i] === 'soundTwin') {
      assert.match(storyHtml, /data-ui="recap-twin-toggle"/);
      assert.match(storyHtml, /NightTwin/);
      assert.match(storyHtml, /142h in 2026/);
      assert.match(storyHtml, /47× by twin/);
      assert.match(storyHtml, /aria-pressed="true"/);
      assert.match(storyHtml, /--rc-twin-aura:#7c3aed/);

      const anonData = {
        ...SAMPLE_DATA,
        twinVisible: false,
        soundTwin: {
          ...SAMPLE_DATA.soundTwin,
          isRevealed: false,
          selfVisible: false,
          name: '',
          urn: null,
          avatarUrl: null,
          subtitleKey: 'twinListener',
        },
      };
      const anonHtml = renderToStaticMarkup(
        createElement(RecapStory, {
          data: anonData,
          acts: allActs,
          index: i,
          held: false,
          muted: false,
          quizState: { trackPick: null, artistPick: null },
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
