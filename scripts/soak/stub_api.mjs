import { createHash } from 'node:crypto';
import { mkdirSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { join } from 'node:path';
import {
  buildArtworkMap,
  buildSoakWav,
  COVER_SIZES,
  coverUrl,
  soakPlaylists,
  soakTracks,
  TRACK_SEEDS,
} from './stub_media.mjs';

function writeCachedImage(imagesRoot, url, png) {
  const key = createHash('sha256').update(url).digest('hex');
  const dir = join(imagesRoot, key.slice(0, 2));
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, key), png);
}

export function seedTempDataDir(root) {
  const stateDir = join(root, 'state');
  const likedDir = join(root, 'cache', 'audio_liked');
  const audioDir = join(root, 'cache', 'audio');
  const imagesRoot = join(root, 'images');
  const localDir = join(root, 'local-music', 'Soak');
  const localCovers = join(root, 'local-covers');

  for (const dir of [stateDir, likedDir, audioDir, imagesRoot, localDir, localCovers]) {
    mkdirSync(dir, { recursive: true });
  }

  writeFileSync(
    join(root, 'sc-settings.json'),
    JSON.stringify({ state: { language: 'en', streamQuality: 'hq' }, version: 27 }),
  );
  writeFileSync(
    join(root, 'sc-auth.json'),
    JSON.stringify({ state: { sessionId: 'soak-session-token' }, version: 0 }),
  );

  const artworks = buildArtworkMap();
  for (const [slug, png] of artworks) {
    for (const sz of COVER_SIZES) writeCachedImage(imagesRoot, coverUrl(slug, sz), png);
  }

  const wav = buildSoakWav(60);
  const tracks = soakTracks();
  const likedUrns = [];
  const tracksByUrn = {};
  for (const tr of tracks) {
    likedUrns.push(tr.urn);
    tracksByUrn[tr.urn] = tr;
    writeFileSync(join(likedDir, `${tr.urn.replaceAll(':', '_')}.audio`), wav);
  }
  writeFileSync(
    join(stateDir, 'offline.json'),
    JSON.stringify({
      version: 1,
      value: {
        likedUrns,
        tracksByUrn,
        updatedAt: Date.now(),
        cacheOrder: likedUrns,
        collections: {},
        pinnedUrns: [],
      },
    }),
  );

  const localPath = join(localDir, '01 - Soak Loop.wav');
  writeFileSync(localPath, wav);
  writeFileSync(join(localCovers, 'soak0001.png'), artworks.get('night-pulse'));
  writeFileSync(
    join(stateDir, 'local.json'),
    JSON.stringify({
      version: 1,
      value: {
        tracks: {
          '1000000000000001': {
            id: '1000000000000001',
            path: localPath,
            title: 'Soak Loop',
            artist: 'Kairo',
            album: 'Night Drive',
            durationMs: 60000,
            cover: 'soak0001.png',
            bytes: wav.length,
            modifiedAt: Math.floor(Date.now() / 1000),
            addedAt: Date.now(),
          },
        },
        order: ['1000000000000001'],
        folders: [localDir],
        excluded: [],
        playlists: [],
      },
    }),
  );

  return { wav, tracks, artworks };
}

function lookupArtwork(artworks, rawUrl) {
  const m = String(rawUrl || '').match(/artworks-([a-z0-9-]+)-(?:large|t\d+x\d+)\.(?:png|jpg|webp)/i);
  if (m && artworks.has(m[1])) return artworks.get(m[1]);
  return artworks.get('night-pulse');
}

export async function startStubApi(wav, artworks) {
  const map = artworks || buildArtworkMap();
  const tracks = soakTracks();
  const playlists = soakPlaylists(tracks);

  const server = createServer((req, res) => {
    const xTarget = req.headers['x-target'];
    if (typeof xTarget === 'string' && xTarget.length > 0) {
      const decoded = Buffer.from(xTarget, 'base64').toString('utf8');
      if (decoded.includes('artworks-') || decoded.includes('sndcdn.com')) {
        const png = lookupArtwork(map, decoded);
        res.writeHead(200, { 'content-type': 'image/png', 'content-length': String(png.length) });
        res.end(png);
        return;
      }
      res.writeHead(404);
      res.end();
      return;
    }

    const urlPath = (req.url || '/').split('?')[0];
    if (urlPath.includes('artworks-') && /\.(png|jpg|webp)$/i.test(urlPath)) {
      const png = lookupArtwork(map, urlPath);
      res.writeHead(200, { 'content-type': 'image/png', 'content-length': String(png.length) });
      res.end(png);
      return;
    }
    if (urlPath === '/me') {
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(
        JSON.stringify({
          id: 7,
          urn: 'soundcloud:users:7',
          username: 'soak',
          full_name: 'Soak User',
          avatar_url: coverUrl('soak-user'),
          public_favorites_count: tracks.length,
          playlist_count: playlists.length,
          followings_count: TRACK_SEEDS.length,
        }),
      );
      return;
    }
    if (urlPath === '/me/subscription') {
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end('{"premium":false}');
      return;
    }
    if (urlPath === '/me/mobile') {
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end('{"available":false,"linked":false}');
      return;
    }
    if (urlPath === '/me/likes/tracks' || urlPath === '/me/play-history/tracks') {
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(JSON.stringify({ collection: tracks, has_more: false }));
      return;
    }
    if (urlPath === '/me/playlists' || urlPath === '/users/soundcloud%3Ausers%3A7/playlists') {
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(JSON.stringify({ collection: playlists, has_more: false }));
      return;
    }
    if (urlPath.startsWith('/tracks/') && urlPath.endsWith('/stream')) {
      const id = urlPath.slice('/tracks/'.length, -'/stream'.length);
      res.writeHead(307, { location: `/audio/${id}` });
      res.end();
      return;
    }
    if (urlPath.startsWith('/audio/')) {
      res.writeHead(200, {
        'content-type': 'audio/wav',
        'content-length': String(wav.length),
        'x-audio-quality': 'hq',
      });
      res.end(wav);
      return;
    }
    res.writeHead(200, { 'content-type': 'application/json' });
    res.end('{}');
  });

  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address();
  return {
    base: `http://127.0.0.1:${port}`,
    close: () => new Promise((resolve) => server.close(() => resolve())),
  };
}

export async function connectHostRpc(issuedUrl) {
  const [base, token] = issuedUrl.split('/#t=');
  if (!base || !token) throw new Error(`Invalid issued URL: ${issuedUrl}`);
  const authRes = await fetch(`${base}/auth`, {
    method: 'POST',
    headers: { 'content-type': 'application/json', origin: base },
    body: JSON.stringify({ token }),
  });
  if (authRes.status !== 204) throw new Error(`Host /auth failed with ${authRes.status}`);
  const cookie = (authRes.headers.get('set-cookie') || '').split(';')[0];
  return {
    base,
    port: Number(new URL(base).port),
    async call(method, args = null) {
      const res = await fetch(`${base}/rpc/${method}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', origin: base, cookie },
        body: JSON.stringify(args),
      });
      const text = await res.text();
      if (!res.ok) throw new Error(`RPC ${method} failed (${res.status}): ${text}`);
      return text ? JSON.parse(text) : null;
    },
  };
}
