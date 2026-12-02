import assert from 'node:assert/strict';
import { test } from 'node:test';
import { validateActions } from './actions.mjs';

const label = { en: 'Go' };

function run(actions, kind = 'chat') {
  const errors = [];
  const out = validateActions(actions, kind, errors, 'news/test-item');
  return { out, errors };
}

test('all valid action types pass', () => {
  const validBatches = [
    [
      { id: 'a1', type: 'link', url: 'https://discord.gg/xQcGBP8fGG', style: 'primary', label },
      { id: 'a2', type: 'route', target: 'page', page: 'discover', label },
      { id: 'a3', type: 'route', target: 'page', page: 'librarySection', param: 'likes', label },
    ],
    [
      { id: 'b1', type: 'route', target: 'page', page: 'track', param: 'soundcloud:tracks:42', label },
      { id: 'b2', type: 'route', target: 'page', page: 'playlist', param: 'soundcloud:playlists:7', label },
      { id: 'b3', type: 'route', target: 'page', page: 'user', param: 'soundcloud:users:9', label },
    ],
    [
      { id: 'c1', type: 'route', target: 'page', page: 'artist', param: 'artist-1', label },
      { id: 'c2', type: 'route', target: 'page', page: 'album', param: 'album-9', label },
      { id: 'c3', type: 'route', target: 'setting', category: 'audio', focus: 'quality', label },
    ],
    [
      { id: 'd1', type: 'route', target: 'theme', themeId: 'bonbon', mode: 'install', label },
      { id: 'd2', type: 'route', target: 'star', intent: 'trial', plan: 'solo', offerId: 'o1', label },
      { id: 'd3', type: 'route', target: 'chat', chat: 'public', label },
    ],
    [
      { id: 'e1', type: 'route', target: 'chat', chat: 'news', label },
      {
        id: 'e2',
        type: 'route',
        target: 'chat',
        chat: { id: '123e4567-e89b-12d3-a456-426614174000' },
        label,
      },
      { id: 'e3', type: 'route', target: 'room', code: 'ABC-123', label },
    ],
    [
      { id: 'f1', type: 'route', target: 'room', hostId: 'user-42', label },
      { id: 'f2', type: 'route', target: 'room', openList: true, label },
      { id: 'f3', type: 'play', media: 'track', urn: 'soundcloud:tracks:123', label },
    ],
    [
      {
        id: 'g1',
        type: 'play',
        media: 'playlist',
        urn: 'soundcloud:playlists:99',
        shuffle: true,
        label,
      },
      { id: 'g2', type: 'play', media: 'album', albumId: 'alb-7', shuffle: false, label },
      { id: 'g3', type: 'play', media: 'station', station: 'home', label },
    ],
    [
      { id: 'h1', type: 'play', media: 'station', station: { cluster: 'freshDrops' }, label },
      {
        id: 'h2',
        type: 'play',
        media: 'station',
        station: { similarUrn: 'soundcloud:tracks:77' },
        label,
      },
      { id: 'h3', type: 'play', media: 'station', station: { artistId: 'art-5' }, label },
    ],
  ];

  for (const batch of validBatches) {
    const { errors } = run(batch, 'chat');
    assert.deepEqual(errors, [], JSON.stringify(batch));
  }
});

test('too many actions per kind and duplicate action ids fail', () => {
  const act = (id) => ({ id, type: 'route', target: 'page', page: 'home', label });
  assert.match(run([act('a'), act('b')], 'banner').errors.join('\n'), /max is 1 for banner/);
  assert.match(
    run([act('a'), act('b'), act('c'), act('d')], 'chat').errors.join('\n'),
    /max is 3 for chat/,
  );
  assert.match(
    run([act('a'), act('b'), act('c'), act('d')], 'announce').errors.join('\n'),
    /max is 3 for announce/,
  );
  assert.match(run([act('dup'), act('dup')], 'chat').errors.join('\n'), /duplicated/);
});

test('invalid link, route and play actions fail', () => {
  const cases = [
    [{ id: 'x', type: 'link', url: 'javascript:alert(1)', label }, /http or https/],
    [{ id: 'x', type: 'link', url: 'data:text/html,hi', label }, /http or https/],
    [{ id: 'x', type: 'route', target: 'page', page: 'secret', label }, /page must be one of/],
    [
      { id: 'x', type: 'route', target: 'page', page: 'home', param: 'extra', label },
      /param is not allowed/,
    ],
    [
      { id: 'x', type: 'route', target: 'page', page: 'librarySection', param: 'unknown', label },
      /param must be one of/,
    ],
    [
      { id: 'x', type: 'route', target: 'page', page: 'track', param: 'bad-urn', label },
      /soundcloud track urn/,
    ],
    [
      { id: 'x', type: 'route', target: 'setting', category: 'hacks', label },
      /category must be one of/,
    ],
    [
      { id: 'x', type: 'route', target: 'theme', themeId: 'tools', label },
      /valid theme id/,
    ],
    [
      { id: 'x', type: 'route', target: 'theme', themeId: 'Bad_Theme', label },
      /valid theme id/,
    ],
    [
      { id: 'x', type: 'route', target: 'star', intent: 'free', label },
      /intent must be one of/,
    ],
    [
      { id: 'x', type: 'route', target: 'chat', chat: { id: 'not-a-uuid' }, label },
      /lowercase UUID/,
    ],
    [
      { id: 'x', type: 'route', target: 'room', code: 'ABC', openList: true, label },
      /exactly one of code, hostId, or openList/,
    ],
    [
      { id: 'x', type: 'route', target: 'room', openList: false, label },
      /openList must be true/,
    ],
    [
      { id: 'x', type: 'play', media: 'track', urn: 'soundcloud:playlists:1', label },
      /soundcloud track urn/,
    ],
    [
      { id: 'x', type: 'play', media: 'playlist', urn: 'bad', label },
      /soundcloud playlist urn/,
    ],
    [
      { id: 'x', type: 'play', media: 'album', albumId: 'bad id!', label },
      /valid album id/,
    ],
    [
      { id: 'x', type: 'play', media: 'station', station: { cluster: 'unknown' }, label },
      /cluster must be one of/,
    ],
    [
      { id: 'x', type: 'play', media: 'station', station: { similarUrn: 'nope' }, label },
      /soundcloud track urn/,
    ],
    [{ id: 'x', type: 'exec', label }, /type must be one of/],
  ];

  for (const [action, pattern] of cases) {
    const { errors } = run([action]);
    assert.ok(
      errors.some((line) => pattern.test(line)),
      `expected ${pattern} for ${JSON.stringify(action)}, got ${errors.join('; ')}`,
    );
  }
});
