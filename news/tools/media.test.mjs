import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { imageSize, sniffImageType } from './image.mjs';
import { loadItem } from './item.mjs';

const fixtures = join(import.meta.dirname, 'fixtures');

function makePng(w, h, pad = 0) {
  const buf = Buffer.alloc(33 + pad);
  Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]).copy(buf, 0);
  buf.writeUInt32BE(13, 8);
  buf.write('IHDR', 12, 'ascii');
  buf.writeUInt32BE(w, 16);
  buf.writeUInt32BE(h, 20);
  return buf;
}

function makeJpeg(w, h) {
  const buf = Buffer.alloc(13);
  buf[0] = 0xff;
  buf[1] = 0xd8;
  buf[2] = 0xff;
  buf[3] = 0xc0;
  buf.writeUInt16BE(9, 4);
  buf[6] = 8;
  buf.writeUInt16BE(h, 7);
  buf.writeUInt16BE(w, 9);
  buf[11] = 0xff;
  buf[12] = 0xd9;
  return buf;
}

function makeGif(w, h) {
  const buf = Buffer.alloc(14);
  buf.write('GIF89a', 0, 'ascii');
  buf.writeUInt16LE(w, 6);
  buf.writeUInt16LE(h, 8);
  buf[13] = 0x3b;
  return buf;
}

function makeWebpVp8x(w, h) {
  const buf = Buffer.alloc(30);
  buf.write('RIFF', 0, 'ascii');
  buf.writeUInt32LE(22, 4);
  buf.write('WEBP', 8, 'ascii');
  buf.write('VP8X', 12, 'ascii');
  buf.writeUInt32LE(10, 16);
  const wm = w - 1;
  const hm = h - 1;
  buf.writeUInt16LE(wm & 0xffff, 24);
  buf[26] = (wm >>> 16) & 0xff;
  buf.writeUInt16LE(hm & 0xffff, 27);
  buf[29] = (hm >>> 16) & 0xff;
  return buf;
}

function makeWebpVp8(w, h) {
  const buf = Buffer.alloc(30);
  buf.write('RIFF', 0, 'ascii');
  buf.writeUInt32LE(22, 4);
  buf.write('WEBP', 8, 'ascii');
  buf.write('VP8 ', 12, 'ascii');
  buf.writeUInt32LE(10, 16);
  buf[23] = 0x9d;
  buf[24] = 0x01;
  buf[25] = 0x2a;
  buf.writeUInt16LE(w, 26);
  buf.writeUInt16LE(h, 28);
  return buf;
}

function makeAvif(w, h) {
  const buf = Buffer.alloc(32);
  buf.writeUInt32BE(16, 0);
  buf.write('ftypavif', 4, 'ascii');
  buf.write('ispe', 16, 'ascii');
  buf.writeUInt32BE(w, 24);
  buf.writeUInt32BE(h, 28);
  return buf;
}

function withMediaItem(id, manifest, files, fn) {
  const base = mkdtempSync(join(tmpdir(), 'news-media-'));
  try {
    const dir = join(base, id);
    mkdirSync(join(dir, 'media'), { recursive: true });
    writeFileSync(join(dir, 'news.json'), JSON.stringify(manifest));
    for (const [name, data] of Object.entries(files)) {
      writeFileSync(join(dir, 'media', name), data);
    }
    return fn(dir);
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
}

test('sniffImageType and imageSize read png, jpeg, webp, gif and avif', () => {
  const cases = [
    ['png', makePng(320, 240), { width: 320, height: 240 }],
    ['jpeg', makeJpeg(800, 600), { width: 800, height: 600 }],
    ['gif', makeGif(120, 90), { width: 120, height: 90 }],
    ['webp', makeWebpVp8x(1920, 1080), { width: 1920, height: 1080 }],
    ['webp', makeWebpVp8(640, 480), { width: 640, height: 480 }],
    ['avif', makeAvif(1280, 720), { width: 1280, height: 720 }],
  ];
  for (const [type, bytes, expected] of cases) {
    assert.equal(sniffImageType(bytes), type);
    assert.deepEqual(imageSize(bytes), expected);
  }
  assert.equal(sniffImageType(Buffer.from('<svg></svg>')), null);
});

test('spoofed bytes and unused media fixtures fail', () => {
  const spoofed = loadItem(join(fixtures, 'spoofed-media'), null);
  assert.equal(spoofed.entry, null);
  assert.match(spoofed.errors.join('\n'), /pic\.webp: content is not webp/);

  const unused = loadItem(join(fixtures, 'unused-media'), null);
  assert.equal(unused.entry, null);
  assert.match(unused.errors.join('\n'), /extra\.png: not referenced/);
});

test('oversized single file, oversized total and oversized dimensions fail', () => {
  const base = (id, paths) => ({
    id,
    kind: 'chat',
    publishedAt: '2026-12-01T10:00:00Z',
    text: { en: { title: 'Pic', body: 'Body' } },
    media: paths.map((p) => ({ path: `media/${p}`, role: 'inline' })),
  });

  const bigOne = withMediaItem(
    'big-one',
    base('big-one', ['huge.png']),
    { 'huge.png': makePng(100, 100, 1_048_577) },
    (dir) => loadItem(dir, null),
  );
  assert.match(bigOne.errors.join('\n'), /bigger than 1 MiB/);

  const pad = 900_000;
  const bigTotal = withMediaItem(
    'big-total',
    base('big-total', ['a.png', 'b.png', 'c.png', 'd.png']),
    {
      'a.png': makePng(100, 100, pad),
      'b.png': makePng(100, 100, pad),
      'c.png': makePng(100, 100, pad),
      'd.png': makePng(100, 100, pad),
    },
    (dir) => loadItem(dir, null),
  );
  assert.match(bigTotal.errors.join('\n'), /more than 3 MiB in total/);

  const bigDims = withMediaItem(
    'big-dims',
    base('big-dims', ['wide.png']),
    { 'wide.png': makePng(5000, 100) },
    (dir) => loadItem(dir, null),
  );
  assert.match(bigDims.errors.join('\n'), /5000x100 is over 4096 px/);
});

test('too many media files, media on banner and svg extension fail', () => {
  const five = ['a.png', 'b.png', 'c.png', 'd.png', 'e.png'];
  const tooManyChat = withMediaItem(
    'five-chat',
    {
      id: 'five-chat',
      kind: 'chat',
      publishedAt: '2026-12-01T10:00:00Z',
      text: { en: { title: 'Five', body: 'Body' } },
      media: five.map((n) => ({ path: `media/${n}`, role: 'inline' })),
    },
    Object.fromEntries(five.map((n) => [n, makePng(10, 10)])),
    (dir) => loadItem(dir, null),
  );
  assert.match(tooManyChat.errors.join('\n'), /max is 4 for chat/);

  const twoAnnounce = withMediaItem(
    'two-ann',
    {
      id: 'two-ann',
      kind: 'announce',
      publishedAt: '2026-12-01T10:00:00Z',
      text: { en: { title: 'Two', body: 'Body' } },
      media: [
        { path: 'media/a.png', role: 'hero' },
        { path: 'media/b.png', role: 'inline' },
      ],
    },
    { 'a.png': makePng(10, 10), 'b.png': makePng(10, 10) },
    (dir) => loadItem(dir, null),
  );
  assert.match(twoAnnounce.errors.join('\n'), /max is 1 for announce/);

  const bannerMedia = withMediaItem(
    'ban-media',
    {
      id: 'ban-media',
      kind: 'banner',
      publishedAt: '2026-12-01T10:00:00Z',
      text: { en: { title: 'Banner' } },
      media: [{ path: 'media/a.png', role: 'cover' }],
    },
    { 'a.png': makePng(10, 10) },
    (dir) => loadItem(dir, null),
  );
  assert.match(bannerMedia.errors.join('\n'), /media is not allowed on a banner/);

  const svgFile = withMediaItem(
    'svg-file',
    {
      id: 'svg-file',
      kind: 'chat',
      publishedAt: '2026-12-01T10:00:00Z',
      text: { en: { title: 'Svg', body: 'Body' } },
    },
    { 'icon.svg': Buffer.from('<svg></svg>') },
    (dir) => loadItem(dir, null),
  );
  assert.match(svgFile.errors.join('\n'), /unsupported extension/);
});

test('media alt length cap fails and OS files are skipped', () => {
  const overAlt = withMediaItem(
    'over-alt',
    {
      id: 'over-alt',
      kind: 'chat',
      publishedAt: '2026-12-01T10:00:00Z',
      text: { en: { title: 'Alt', body: 'Body' } },
      media: [{ path: 'media/a.png', role: 'cover', alt: { en: 'a'.repeat(161) } }],
    },
    { 'a.png': makePng(100, 100) },
    (dir) => loadItem(dir, null),
  );
  assert.match(overAlt.errors.join('\n'), /alt\.en must be 1-160/);

  const withOs = withMediaItem(
    'os-skip',
    {
      id: 'os-skip',
      kind: 'chat',
      publishedAt: '2026-12-01T10:00:00Z',
      target: { strictLang: true },
      text: { en: { title: 'Clean', body: 'Body' } },
      media: [{ path: 'media/a.png', role: 'cover' }],
    },
    { 'a.png': makePng(100, 100), '.DS_Store': Buffer.from('x') },
    (dir) => loadItem(dir, null),
  );
  assert.deepEqual(withOs.errors, []);
  assert.equal(withOs.entry.media.length, 1);
});
