import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite, uiPath } from './harness.mjs';

let vite;
let store;
let version = 1;

function setSlice(key, value) {
  version += 1;
  store.apply({ key, version, value });
}

before(async () => {
  vite = await createUiVite();
  store = await vite.ssrLoadModule('/src/core/store.ts');
});

after(async () => {
  await vite.close();
});

test('SoundHead renders only a single TrackRating badge without duplicate HQ span', async () => {
  const { SoundHead } = await vite.ssrLoadModule('/src/sound/SoundHead.tsx');

  setSlice('ui.player_track', {
    urn: 'soundcloud:tracks:100',
    is_local: false,
    title: 'Test',
    artist: 'Artist',
    cover_raw: null,
    primary_artist_id: null,
    user_urn: null,
    artist_route: null,
    album_route: null,
    album_title: null,
    quality: 'hq',
    duration_ms: 120000,
    rating: { tier: 'analyzed', quality: 'hq' },
    has_video: false,
  });

  const html = renderToStaticMarkup(createElement(SoundHead));
  assert.doesNotMatch(html, /class="sound-q/);
  assert.equal((html.match(/data-ui="player-rating"/g) ?? []).length, 1);
  assert.equal((html.match(/>HQ</g) ?? []).length, 1);
  assert.match(html, /class="ui-rating__tier">A</);
});

test('SoundHead renders quality via TrackRating when rating is null and sound-q for local tracks', async () => {
  const { SoundHead } = await vite.ssrLoadModule('/src/sound/SoundHead.tsx');

  setSlice('ui.player_track', {
    urn: 'soundcloud:tracks:101',
    is_local: false,
    title: 'Quality Only',
    artist: 'Artist',
    cover_raw: null,
    primary_artist_id: null,
    user_urn: null,
    artist_route: null,
    album_route: null,
    album_title: null,
    quality: 'hq',
    duration_ms: 120000,
    rating: null,
    has_video: false,
  });

  const qualityOnly = renderToStaticMarkup(createElement(SoundHead));
  assert.doesNotMatch(qualityOnly, /class="sound-q/);
  assert.equal((qualityOnly.match(/data-ui="player-rating"/g) ?? []).length, 1);
  assert.equal((qualityOnly.match(/>HQ</g) ?? []).length, 1);

  setSlice('ui.player_track', {
    urn: 'local:1',
    is_local: true,
    title: 'Local',
    artist: 'Artist',
    cover_raw: null,
    primary_artist_id: null,
    user_urn: null,
    artist_route: null,
    album_route: null,
    album_title: null,
    quality: null,
    duration_ms: 120000,
    rating: null,
    has_video: false,
  });

  const localHtml = renderToStaticMarkup(createElement(SoundHead));
  assert.match(localHtml, /class="sound-q"/);
  assert.doesNotMatch(localHtml, /data-ui="player-rating"/);
});

test('PlayerButtons quality slot renders only TrackRating without duplicate npb-qual', async () => {
  const { renderPlayerButton } = await vite.ssrLoadModule('/src/player/PlayerButtons.tsx');

  setSlice('ui.player_track', {
    urn: 'soundcloud:tracks:102',
    is_local: false,
    title: 'Test',
    artist: 'Artist',
    cover_raw: null,
    primary_artist_id: null,
    user_urn: null,
    artist_route: null,
    album_route: null,
    album_title: null,
    quality: 'hq',
    duration_ms: 120000,
    rating: { tier: 'analyzed', quality: 'hq' },
    has_video: false,
  });

  const html = renderToStaticMarkup(renderPlayerButton('quality'));
  assert.doesNotMatch(html, /class="npb-qual"/);
  assert.equal((html.match(/data-ui="player-rating"/g) ?? []).length, 1);
  assert.equal((html.match(/>HQ</g) ?? []).length, 1);

  const soundCss = readFileSync(uiPath('src/sound/sound.css'), 'utf8');
  const playerCss = readFileSync(uiPath('src/player/PlayerParts.css'), 'utf8');
  assert.doesNotMatch(soundCss, /\.sound-q\.is-hi/);
  assert.doesNotMatch(playerCss, /\.npb-qual\.is-hi/);
});
