import assert from 'node:assert/strict';
import test from 'node:test';
import { createUiVite } from './harness.mjs';

test('profileRoute formats SoundCloud and native scd_* user IDs', async () => {
  const vite = await createUiVite();
  try {
    const { profileRoute } = await vite.ssrLoadModule('/src/chat/format.ts');
    assert.equal(profileRoute('1053353218'), '/user/soundcloud%3Ausers%3A1053353218');
    assert.equal(
      profileRoute('soundcloud:users:1053353218'),
      '/user/soundcloud%3Ausers%3A1053353218',
    );
    assert.equal(profileRoute('scd_797234056932213'), '/user/scd%3Ausers%3Ascd_797234056932213');
    assert.equal(
      profileRoute('scd:users:scd_797234056932213'),
      '/user/scd%3Ausers%3Ascd_797234056932213',
    );
    assert.equal(profileRoute('   '), null);
  } finally {
    await vite.close();
  }
});

test('routeForUrn resolves SoundCloud and native scd:users:* URNs', async () => {
  const vite = await createUiVite();
  try {
    const { routeForUrn } = await vite.ssrLoadModule('/src/shell/ActionHistoryButton.tsx');
    assert.equal(
      routeForUrn('soundcloud:users:1053353218'),
      '/user/soundcloud%3Ausers%3A1053353218',
    );
    assert.equal(
      routeForUrn('scd:users:scd_797234056932213'),
      '/user/scd%3Ausers%3Ascd_797234056932213',
    );
    assert.equal(routeForUrn('soundcloud:tracks:42'), '/track/soundcloud%3Atracks%3A42');
    assert.equal(routeForUrn('soundcloud:playlists:7'), '/playlist/soundcloud%3Aplaylists%3A7');
    assert.equal(routeForUrn(null), null);
  } finally {
    await vite.close();
  }
});
