import { deflateSync } from 'node:zlib';

export const COVER_SIZES = ['large', 't200x200', 't300x300', 't500x500'];

export const TRACK_SEEDS = [
  { id: 101, slug: 'night-pulse', title: 'Neon Transit', userId: 11, artist: 'Kairo', userSlug: 'kairo', palette: [[255, 72, 132], [116, 48, 214], [14, 18, 52]] },
  { id: 102, slug: 'cyan-drift', title: 'Glass Harbor', userId: 12, artist: 'Vesper', userSlug: 'vesper', palette: [[0, 214, 255], [46, 92, 224], [12, 20, 48]] },
  { id: 103, slug: 'amber-dusk', title: 'Solar Signal', userId: 13, artist: 'Northwave', userSlug: 'northwave', palette: [[255, 146, 52], [224, 54, 108], [28, 14, 42]] },
  { id: 104, slug: 'jade-echo', title: 'Velvet Tide', userId: 14, artist: 'Lumen', userSlug: 'lumen', palette: [[72, 226, 168], [28, 124, 148], [10, 24, 38]] },
  { id: 105, slug: 'violet-fog', title: 'Midnight Loop', userId: 15, artist: 'Sable', userSlug: 'sable', palette: [[188, 108, 255], [255, 86, 168], [22, 12, 46]] },
];

const EXTRA_COVERS = [
  { slug: 'soak-user', palette: [[96, 165, 250], [168, 85, 247], [17, 24, 39]] },
  { slug: 'pl-night-drive', palette: [[244, 63, 94], [139, 92, 246], [15, 23, 42]] },
  { slug: 'pl-after-hours', palette: [[20, 184, 166], [59, 130, 246], [15, 23, 42]] },
  { slug: 'kairo', palette: [[251, 113, 133], [192, 132, 252], [30, 27, 75]] },
  { slug: 'vesper', palette: [[56, 189, 248], [99, 102, 241], [15, 23, 42]] },
  { slug: 'northwave', palette: [[251, 191, 36], [244, 63, 94], [39, 20, 40]] },
  { slug: 'lumen', palette: [[52, 211, 153], [14, 165, 233], [12, 28, 42]] },
  { slug: 'sable', palette: [[192, 132, 252], [244, 114, 182], [24, 16, 48]] },
];

export function coverUrl(slug, size = 'large') {
  return `https://i1.sndcdn.com/artworks-${slug}-${size}.png`;
}

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    c ^= buf[i];
    for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (0xedb88320 & -(c & 1));
  }
  return (c ^ 0xffffffff) >>> 0;
}

function pngChunk(type, data) {
  const head = Buffer.alloc(8);
  head.writeUInt32BE(data.length, 0);
  head.write(type, 4, 4, 'ascii');
  const tail = Buffer.alloc(4);
  tail.writeUInt32BE(crc32(Buffer.concat([head.subarray(4), data])), 0);
  return Buffer.concat([head, data, tail]);
}

function renderArtworkPng(palette, size = 160) {
  const [a, b, c] = palette;
  const raw = Buffer.alloc((size * 4 + 1) * size);
  for (let y = 0; y < size; y++) {
    const off = y * (size * 4 + 1);
    raw[off] = 0;
    const fy = y / size;
    for (let x = 0; x < size; x++) {
      const fx = x / size;
      const t = Math.min(1, Math.max(0, fx * 0.55 + fy * 0.45));
      const glow = Math.hypot(fx - 0.66, fy - 0.32);
      const mix = Math.min(1, Math.max(0, 1 - glow * 1.8));
      const ring = Math.max(0, 1 - Math.abs(Math.hypot(fx - 0.34, fy - 0.68) - 0.22) * 9) * 0.3;
      const p = off + 1 + x * 4;
      for (let ch = 0; ch < 3; ch++) {
        const base = a[ch] * (1 - t) + c[ch] * t;
        const lit = base * (1 - mix * 0.5) + b[ch] * (mix * 0.5) + a[ch] * ring;
        raw[p + ch] = Math.max(0, Math.min(255, Math.round(lit)));
      }
      raw[p + 3] = 255;
    }
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    pngChunk('IHDR', ihdr),
    pngChunk('IDAT', deflateSync(raw)),
    pngChunk('IEND', Buffer.alloc(0)),
  ]);
}

export function buildArtworkMap() {
  const map = new Map();
  for (const seed of TRACK_SEEDS) map.set(seed.slug, renderArtworkPng(seed.palette));
  for (const extra of EXTRA_COVERS) map.set(extra.slug, renderArtworkPng(extra.palette));
  return map;
}

export function buildSoakWav(durationSec = 60) {
  const sampleRate = 8000;
  const samples = sampleRate * durationSec;
  const buf = Buffer.alloc(44 + samples);
  buf.write('RIFF', 0, 4, 'ascii');
  buf.writeUInt32LE(36 + samples, 4);
  buf.write('WAVEfmt ', 8, 8, 'ascii');
  buf.writeUInt32LE(16, 16);
  buf.writeUInt16LE(1, 20);
  buf.writeUInt16LE(1, 22);
  buf.writeUInt32LE(sampleRate, 24);
  buf.writeUInt32LE(sampleRate, 28);
  buf.writeUInt16LE(1, 32);
  buf.writeUInt16LE(8, 34);
  buf.write('data', 36, 4, 'ascii');
  buf.writeUInt32LE(samples, 40);
  const cycleLen = Math.min(samples, 16000);
  const cycle = Buffer.alloc(cycleLen);
  let rng = 0x12345678;
  for (let i = 0; i < cycleLen; i++) {
    const t = i / sampleRate;
    const beat = 0.6 + 0.4 * Math.sin(t * Math.PI * 4);
    const sweep = 0.5 + 0.5 * Math.cos(t * Math.PI);
    rng = (Math.imul(rng, 1664525) + 1013904223) >>> 0;
    const noise = ((rng >>> 24) / 255 - 0.5) * 0.25;
    const wave =
      Math.sin(t * Math.PI * 148) * 0.34 +
      Math.sin(t * Math.PI * 296) * 0.24 +
      Math.sin(t * Math.PI * 620) * 0.2 * sweep +
      Math.sin(t * Math.PI * 1280) * 0.16 * beat +
      noise;
    cycle[i] = Math.max(16, Math.min(240, Math.round(128 + wave * beat * 92)));
  }
  for (let off = 0; off < samples; off += cycleLen) {
    cycle.copy(buf, 44 + off, 0, Math.min(cycleLen, samples - off));
  }
  return buf;
}

export function soakTracks() {
  return TRACK_SEEDS.map((s) => ({
    id: s.id,
    urn: `soundcloud:tracks:${s.id}`,
    title: `${s.artist} - ${s.title}`,
    duration: 60000,
    artwork_url: coverUrl(s.slug),
    permalink_url: `https://soundcloud.com/soak/${s.slug}`,
    user: {
      id: s.userId,
      urn: `soundcloud:users:${s.userId}`,
      username: s.artist,
      avatar_url: coverUrl(s.userSlug),
    },
  }));
}

export function soakPlaylists(tracks) {
  return [
    {
      id: 501,
      urn: 'soundcloud:playlists:501',
      title: 'Night Drive',
      track_count: tracks.length,
      duration: tracks.length * 60000,
      artwork_url: coverUrl('pl-night-drive'),
      tracks,
      user: { id: 7, urn: 'soundcloud:users:7', username: 'soak', avatar_url: coverUrl('soak-user') },
    },
    {
      id: 502,
      urn: 'soundcloud:playlists:502',
      title: 'After Hours',
      track_count: 3,
      duration: 180000,
      artwork_url: coverUrl('pl-after-hours'),
      tracks: tracks.slice(0, 3),
      user: { id: 12, urn: 'soundcloud:users:12', username: 'Vesper', avatar_url: coverUrl('vesper') },
    },
  ];
}
