import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite, uiPath } from './harness.mjs';

let vite;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

test('Shelf chevron icons share matching 24x24 geometry and arrow buttons reset padding', async () => {
  const { ChevronLeftIcon } = await vite.ssrLoadModule('/src/ui/ShellIcons.tsx');
  const { ChevronRightIcon } = await vite.ssrLoadModule('/src/ui/AppIcons.tsx');

  const left = renderToStaticMarkup(createElement(ChevronLeftIcon, { size: 18 }));
  const right = renderToStaticMarkup(createElement(ChevronRightIcon, { size: 18 }));

  assert.match(left, /viewBox="0 0 24 24"/);
  assert.match(right, /viewBox="0 0 24 24"/);
  assert.match(left, /stroke-width="1\.9"/);
  assert.match(right, /stroke-width="1\.9"/);

  const shelfCss = readFileSync(uiPath('src/ui/Shelf.css'), 'utf8');
  const arrowRule = shelfCss.match(/\.ui-shelf__arrow\s*\{([^}]*)\}/);
  assert.ok(arrowRule, 'expected .ui-shelf__arrow rule');
  assert.match(arrowRule[1], /padding:\s*0\s*;/);

  const hostCss = readFileSync(uiPath('src/host-status/HostStatus.css'), 'utf8');
  const hostRemoteCss = readFileSync(uiPath('src/host-status/HostStatusRemote.css'), 'utf8');
  assert.doesNotMatch(hostCss, /\.hs-head\b/);
  assert.doesNotMatch(hostRemoteCss, /\.hs-actions\b/);
});

test('Circular pause and action buttons reset button padding and disable flex shrink', () => {
  const crowCss = readFileSync(uiPath('src/ui/CollectionTrackRow.css'), 'utf8');
  const idxRule = crowCss.match(/\.ui-crow__idx\s*\{([^}]*)\}/);
  const playRule = crowCss.match(/\.ui-crow__play\s*\{([^}]*)\}/);
  assert.ok(idxRule && playRule);
  assert.match(idxRule[1], /padding:\s*0\s*;/);
  assert.match(playRule[1], /flex-shrink:\s*0\s*;/);

  const peopleCss = readFileSync(uiPath('src/people/PeopleActions.css'), 'utf8');
  const iconRule = peopleCss.match(/\.pp-act-icon\s*\{([^}]*)\}/);
  const primaryIc = peopleCss.match(/\.pp-act-primary__ic\s*\{([^}]*)\}/);
  assert.ok(iconRule && primaryIc);
  assert.match(iconRule[1], /padding:\s*0\s*;/);
  assert.match(iconRule[1], /flex-shrink:\s*0\s*;/);
  assert.match(primaryIc[1], /flex-shrink:\s*0\s*;/);

  const userTabsCss = readFileSync(uiPath('src/people/UserTabsSection.css'), 'utf8');
  assert.match(
    userTabsCss.match(/\.usr-pl-card__play\s*\{([^}]*)\}/)?.[1] ?? '',
    /padding:\s*0\s*;/,
  );

  const waveSecCss = readFileSync(uiPath('src/people/ArtistWaveSection.css'), 'utf8');
  assert.match(waveSecCss.match(/\.art-wave__toggle\s*\{([^}]*)\}/)?.[1] ?? '', /padding:\s*0\s*;/);

  const discCss = readFileSync(uiPath('src/discover/DiscoverTerritory.css'), 'utf8');
  assert.match(discCss.match(/\.at-feat-play\s*\{([^}]*)\}/)?.[1] ?? '', /padding:\s*0\s*;/);

  const recapCss = readFileSync(uiPath('src/recap/recap-cards.css'), 'utf8');
  assert.match(recapCss.match(/\.rc-tchip__play\s*\{([^}]*)\}/)?.[1] ?? '', /padding:\s*0\s*;/);
});

test('WaveTabs hooks wheel scroller with active hydration guard and directional fade masks', async () => {
  const tsx = readFileSync(uiPath('src/home/WavePane.tsx'), 'utf8');
  const css = readFileSync(uiPath('src/home/WavePane.css'), 'utf8');
  assert.match(tsx, /useChipScroller\(stripRef,\s*stations\.length\s*>\s*0,\s*tabsRef\)/);
  assert.match(css, /\.wv-strip\[data-after\]/);
  assert.match(css, /\.wv-strip\[data-before\]/);

  const { markChipEdges } = await vite.ssrLoadModule('/src/ui/chipStrip.ts');
  const attrs = new Map();
  const fakeRow = {
    scrollLeft: 0,
    scrollWidth: 420,
    clientWidth: 200,
    toggleAttribute(name, force) {
      attrs.set(name, Boolean(force));
    },
  };
  markChipEdges(fakeRow);
  assert.equal(attrs.get('data-before'), false);
  assert.equal(attrs.get('data-after'), true);
  fakeRow.scrollLeft = 220;
  markChipEdges(fakeRow);
  assert.equal(attrs.get('data-before'), true);
  assert.equal(attrs.get('data-after'), false);
});

test('Shelves release vertical gestures and wheel input at their edges', async (ctx) => {
  const { bindShelfWheel } = await vite.ssrLoadModule('/src/ui/chipStrip.ts');
  const row = Object.assign(new EventTarget(), {
    scrollWidth: 450,
    clientWidth: 200,
    scrollLeft: 0,
  });
  const wheel = (element, deltaY, shiftKey = false, extra = {}) => {
    const event = Object.assign(new Event('wheel', { cancelable: true }), {
      deltaY,
      deltaMode: 0,
      deltaX: 0,
      shiftKey,
      ...extra,
    });
    element.dispatchEvent(event);
    return event.defaultPrevented;
  };
  const old = globalThis.getComputedStyle;
  globalThis.getComputedStyle = () => ({ direction: 'ltr' });
  ctx.after(() => {
    if (old) globalThis.getComputedStyle = old;
    else delete globalThis.getComputedStyle;
  });
  const unbind = bindShelfWheel(row);
  assert.equal(wheel(row, 100), false);
  assert.equal(wheel(row, -100, true), false);
  assert.equal(wheel(row, 100, true), true);
  assert.equal(row.scrollLeft, 100);
  unbind();
  const releaseChips = bindShelfWheel(row, row);
  assert.equal(wheel(row, -100), true);
  assert.equal(row.scrollLeft, 0);
  releaseChips();
  assert.equal(wheel(row, 100), false);
  row.scrollLeft = 100;
  const activity = new EventTarget();
  const release = bindShelfWheel(row, activity);
  assert.equal(wheel(activity, 20, false, { metaKey: true }), false);
  assert.equal(wheel(activity, 150), true);
  assert.equal(wheel(activity, 20), false);
  row.scrollLeft = 249.2;
  assert.equal(wheel(activity, 20), false);
  assert.equal(wheel(activity, -20), true);
  release();
  assert.equal(wheel(activity, -20), false);
});

test('ActivityShelf and TabDock use non-passive horizontal wheel scroller instead of passive onWheel', () => {
  const actTsx = readFileSync(uiPath('src/home/ActivityShelf.tsx'), 'utf8');
  const actCss = readFileSync(uiPath('src/home/activity.css'), 'utf8');
  assert.match(actTsx, /useChipScroller\(railRef,\s*items\.length\s*>\s*0\)/);
  assert.doesNotMatch(actTsx, /onWheel/);
  assert.match(actCss, /overflow-y:\s*hidden;/);
  assert.match(actCss, /overscroll-behavior-x:\s*contain;/);
  assert.match(actCss, /\.hm-act__rail\[data-after\]/);
  assert.match(actCss, /\.hm-act__rail\[data-before\]/);

  const dockTsx = readFileSync(uiPath('src/people/TabDock.tsx'), 'utf8');
  assert.match(dockTsx, /useChipScroller\(dockRef,\s*tabs\.length\s*>\s*0\)/);
  assert.doesNotMatch(dockTsx, /onWheel/);
});

test('Window controls stay unfocusable so Space toggles playback instead of minimizing', () => {
  const titlebar = readFileSync(uiPath('src/shell/Titlebar.tsx'), 'utf8');
  const runtime = readFileSync(uiPath('src/shell/ShellRuntime.tsx'), 'utf8');
  assert.match(titlebar, /tabIndex=\{-1\}/);
  assert.match(titlebar, /onMouseDown=\{keepFocusOff\}/);
  assert.match(runtime, /closest\('\[data-ui="window-controls"\]'\)/);
});

test('TrackRow renders clickable artist link buttons for subtitle and neighbor-artist title', async () => {
  const { TrackRow } = await vite.ssrLoadModule('/src/ui/TrackRow.tsx');
  const html = renderToStaticMarkup(
    createElement(TrackRow, {
      cover: null,
      title: 'Track Title',
      subtitle: 'Primary Artist',
      onPlay: () => {},
      onSubtitleClick: () => {},
    }),
  );

  assert.match(
    html,
    /<button[^>]*data-ui="artist-name"[^>]*class="ui-trow__sub ui-trow__sub--link"/,
  );

  const artistHtml = renderToStaticMarkup(
    createElement(TrackRow, {
      cover: null,
      title: 'Neighbor Artist',
      subtitle: 'Track Title',
      round: true,
      onPlay: () => {},
      onTitleClick: () => {},
    }),
  );

  assert.match(
    artistHtml,
    /<button[^>]*data-ui="artist-name"[^>]*class="ui-trow__title ui-trow__title--link"/,
  );
});
