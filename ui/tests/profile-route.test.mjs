import assert from 'node:assert/strict';
import test from 'node:test';
import { createUiVite } from './harness.mjs';

test('activity and room profile links use the same key as the loaded user', async () => {
  const vite = await createUiVite();
  try {
    const { matchRoute, profileRoute } = await vite.ssrLoadModule('/src/router/routes.ts');
    for (const [id, urn] of [
      ['42', 'soundcloud:users:42'],
      ['soundcloud:users:42', 'soundcloud:users:42'],
      ['scd_73', 'scd:users:scd_73'],
      ['scd:users:scd_73', 'scd:users:scd_73'],
      ['soundcloud:users:scd_73', 'scd:users:scd_73'],
    ]) {
      assert.equal(matchRoute(`/user/${encodeURIComponent(id)}`).urn, urn);
      assert.equal(profileRoute(id), `/user/${encodeURIComponent(urn)}`);
      assert.equal(matchRoute(profileRoute(id)).urn, urn);
    }
    assert.equal(profileRoute('  '), null);
    assert.equal(matchRoute('/track/42').urn, '42');
  } finally {
    await vite.close();
  }
});

test('profile ignores the previous user and shows private, missing and available states', async (t) => {
  const vite = await createUiVite([
    {
      name: 'profile-fixture',
      enforce: 'pre',
      resolveId(id, parent) {
        if (parent?.endsWith('/people/UserPage.tsx') && id.startsWith('.') && !id.endsWith('.css'))
          return '\0profile-mocks';
      },
      load(id) {
        if (id !== '\0profile-mocks') return;
        return `
        export const state = {};
        export const useSlice = (_, pick) => pick(state.hero);
        export const useT = () => k => k, useCanGoBack = () => false;
        export const useArtistStudio = () => ({
          isArtist: false,
          profileDismissed: false,
          dismissProfile: () => {},
          openStudio: () => {},
        });
        export const StudioCard = () => null;
        export const Empty = ({title}) => title, Skeleton = () => 'loading', ProfileScope = 'div',
          UserHeroSection = () => 'ready', UserMyMusic = () => null, UserTabsPanel = () => null,
          TabDock = () => null, Button = () => null, SearchIcon = 'i', UserIcon = 'i',
          LockIcon = 'i', DatabaseIcon = 'i', RefreshIcon = 'i';
      `;
      },
    },
  ]);
  t.after(() => vite.close());
  const { UserPage } = await vite.ssrLoadModule('/src/people/UserPage.tsx');
  const { state } = await vite.ssrLoadModule('\0profile-mocks');
  const { renderToStaticMarkup } = await import('react-dom/server');
  const { createElement } = await import('react');
  const urn = 'soundcloud:users:42';
  const render = (hero) => {
    state.hero = hero;
    return renderToStaticMarkup(createElement(UserPage, { urn }));
  };
  assert.match(render({ urn: 'soundcloud:users:1', loaded: true }), /loading/);
  assert.match(render({ urn, error_kind: 'private' }), /usrPrivate/);
  assert.match(render({ urn, error_kind: 'not_found' }), /usrNotFound/);
  assert.match(render({ urn, loaded: true }), /ready/);
});
