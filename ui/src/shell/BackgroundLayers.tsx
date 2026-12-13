import { type CSSProperties, memo } from 'react';
import { useSlice } from '../core';
import type { AmbientSceneView, GlowSceneView } from '../core/gen/rpc';
import { usePathname } from '../router';
import { imageProxyUrl, SafeImg, StarIcon, useReducedMotion } from '../ui';
import './BackgroundLayers.css';

const GRAIN_BG =
  "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='140' height='140'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.8' numOctaves='2' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)'/%3E%3C/svg%3E\")";

type WallView = {
  url: string | null;
  opacity: number;
  dim: number;
  blur: number;
};

type GlowLevel = 'calm' | 'page' | 'star';

type CoverTintView = {
  enabled: boolean;
  animate: boolean;
  a: string | null;
  b: string | null;
};

type StarPerf = {
  light: boolean;
  ratio: number;
};

type PageGlowData = {
  level: GlowLevel;
  colors: readonly string[] | null;
  stars: readonly string[] | null;
  noMotion?: boolean;
};

const PAGE_STAR_SEEDS = Array.from({ length: 46 }, (_, i) => {
  const k = i + 7;
  return {
    i,
    size: 6 + ((k * 7) % 14),
    left: (k * 37) % 100,
    top: (k * 53) % 100,
    rot: (k * 41) % 360,
    delay: (k * 0.27) % 5,
    duration: 4 + (k % 5),
    min: (0.18 + (k % 4) * 0.06) * 0.7,
    max: (0.55 + (k % 4) * 0.12) * 0.7,
  };
});

const PAGE_DOT_SEEDS = Array.from({ length: 44 }, (_, i) => ({
  i,
  size: 2 + (i % 3),
  left: (i * 71) % 100,
  top: (i * 29) % 100,
  delay: (i * 0.31) % 4,
  duration: 3 + (i % 4),
  min: (0.2 + (i % 3) * 0.1) * 0.7,
  max: (0.55 + (i % 3) * 0.12) * 0.7,
}));

function sameWall(a: WallView, b: WallView): boolean {
  return a.url === b.url && a.opacity === b.opacity && a.dim === b.dim && a.blur === b.blur;
}

function sameGlow(a: GlowSceneView | undefined, b: GlowSceneView | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.live === b.live &&
    a.animate === b.animate &&
    a.drift === b.drift &&
    a.a === b.a &&
    a.b === b.b &&
    a.c === b.c
  );
}

function sameCoverTint(a: CoverTintView, b: CoverTintView): boolean {
  return a.enabled === b.enabled && a.animate === b.animate && a.a === b.a && a.b === b.b;
}

function sameAmbient(a: AmbientSceneView | undefined, b: AmbientSceneView | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.live === b.live && a.animate === b.animate && a.coverRaw === b.coverRaw;
}

function sameStarPerf(a: StarPerf, b: StarPerf): boolean {
  return a.light === b.light && a.ratio === b.ratio;
}

function packList(items: readonly string[]): string {
  return items.join('|');
}

function unpackList(raw: string | null): readonly string[] | null {
  if (!raw) return null;
  const parts = raw.split('|').filter(Boolean);
  return parts.length > 0 ? parts : null;
}

export const WallpaperLayer = memo(function WallpaperLayer() {
  const light = useSlice('ui.perf', (p) => p?.light ?? false);
  const wall = useSlice(
    'wallpaper.state',
    (w): WallView => ({
      url: w?.url ?? null,
      opacity: w?.opacity ?? 0.35,
      dim: w?.dim ?? 0,
      blur: w?.blur ?? 0,
    }),
    sameWall,
  );
  if (!wall.url) return null;

  const vignetteAlpha = (0.4 + wall.opacity * 0.45).toFixed(3);
  const topAlpha = (0.45 + wall.opacity * 0.4).toFixed(3);
  const botAlpha = (0.52 + wall.opacity * 0.4).toFixed(3);
  const leftAlpha = (0.28 + wall.opacity * 0.35).toFixed(3);

  return (
    <div className="sh-wall" aria-hidden="true">
      <SafeImg
        src={wall.url}
        alt=""
        className="sh-wall__img"
        style={wall.blur > 0 ? { filter: `blur(${wall.blur}px)` } : undefined}
        draggable={false}
      />
      <div
        className="sh-wall__vignette"
        style={{
          background: `radial-gradient(125% 110% at 50% 38%, transparent 38%, rgb(var(--paper) / ${vignetteAlpha}) 100%)`,
        }}
      />
      <div
        className="sh-wall__leg-top"
        style={{
          background: `linear-gradient(to bottom, rgb(var(--paper) / ${topAlpha}), transparent)`,
        }}
      />
      <div
        className="sh-wall__leg-bot"
        style={{
          background: `linear-gradient(to top, rgb(var(--paper) / ${botAlpha}), transparent)`,
        }}
      />
      <div
        className="sh-wall__leg-left"
        style={{
          background: `linear-gradient(to right, rgb(var(--paper) / ${leftAlpha}), transparent)`,
        }}
      />
      {wall.dim > 0 && <div className="sh-wall__dim" style={{ opacity: wall.dim }} />}
      {!light && <div className="sh-wall__grain" style={{ backgroundImage: GRAIN_BG }} />}
    </div>
  );
});

export const CoverTint = memo(function CoverTint() {
  const reduced = useReducedMotion();
  const tint = useSlice(
    'ui.scene_glow',
    (s): CoverTintView => ({
      enabled: s?.coverTint ?? false,
      animate: s?.animate ?? true,
      a: s?.coverA ?? null,
      b: s?.coverB ?? null,
    }),
    sameCoverTint,
  );
  if (!tint.enabled) return null;

  const style = {
    ['--cover-a' as string]: tint.a ?? 'transparent',
    ['--cover-b' as string]: tint.b ?? 'transparent',
    opacity: tint.a ? 1 : 0,
  } as CSSProperties;

  return (
    <div
      aria-hidden="true"
      className="sh-cover-tint"
      data-animate={tint.animate && !reduced ? '' : undefined}
      style={style}
    />
  );
});

const PageStarField = memo(function PageStarField({
  orbs,
  reduced,
}: {
  orbs: readonly string[];
  reduced: boolean;
}) {
  const perf = useSlice(
    'ui.perf',
    (p): StarPerf => ({
      light: p?.light ?? false,
      ratio: p?.authStarRatio ?? 1,
    }),
    sameStarPerf,
  );
  if (perf.light || perf.ratio <= 0 || orbs.length === 0) return null;

  const dotCount = Math.ceil(PAGE_DOT_SEEDS.length * perf.ratio);
  const starCount = Math.ceil(PAGE_STAR_SEEDS.length * perf.ratio);
  const dots = PAGE_DOT_SEEDS.slice(0, dotCount);
  const stars = PAGE_STAR_SEEDS.slice(0, starCount);
  const animate = !reduced;

  return (
    <div className="sh-stars" aria-hidden="true">
      {dots.map((d) => {
        const color = orbs[d.i % orbs.length];
        return (
          <div
            key={`d-${d.i}`}
            className={animate ? 'sh-star-dot sh-star-twinkle' : 'sh-star-dot'}
            style={
              {
                width: `${d.size}px`,
                height: `${d.size}px`,
                left: `${d.left}%`,
                top: `${d.top}%`,
                background: color,
                opacity: animate ? undefined : d.max,
                ['--min' as string]: d.min,
                ['--max' as string]: d.max,
                ['--st-dur' as string]: `${d.duration}s`,
                ['--st-del' as string]: `${d.delay}s`,
              } as CSSProperties
            }
          />
        );
      })}
      {stars.map((s) => {
        const color = orbs[s.i % orbs.length];
        return (
          <div
            key={`s-${s.i}`}
            className={animate ? 'sh-star-glyph sh-star-twinkle' : 'sh-star-glyph'}
            style={
              {
                left: `${s.left}%`,
                top: `${s.top}%`,
                color,
                opacity: animate ? undefined : s.max,
                transform: `rotate(${s.rot}deg)`,
                ['--min' as string]: s.min,
                ['--max' as string]: s.max,
                ['--st-dur' as string]: `${s.duration}s`,
                ['--st-del' as string]: `${s.delay}s`,
              } as CSSProperties
            }
          >
            <StarIcon size={s.size} filled />
          </div>
        );
      })}
    </div>
  );
});

const PageGlowCanvas = memo(function PageGlowCanvas({
  scene,
  reduced,
  data,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
  data: PageGlowData;
}) {
  const calmLive = scene?.live ?? true;
  const effectiveLevel = data.level === 'calm' && !calmLive ? 'off' : data.level;
  const animate = (scene?.animate ?? true) && !reduced && !data.noMotion;
  const drift = (scene?.drift ?? true) && !reduced && !data.noMotion;

  const list = data.colors && data.colors.length > 0 ? data.colors : null;
  const a = list ? list[0] : (scene?.a ?? 'var(--color-accent)');
  const b = list ? list[1 % list.length] : (scene?.b ?? 'var(--color-accent)');
  const c = list ? list[2 % list.length] : (scene?.c ?? 'var(--color-accent-hover)');

  const style = {
    ['--glow-a' as string]: a,
    ['--glow-b' as string]: b,
    ['--glow-c' as string]: c,
  } as CSSProperties;

  return (
    <div
      data-ui="page-glow"
      data-level={effectiveLevel}
      data-animate={animate ? '' : undefined}
      data-drift={drift ? '' : undefined}
      style={style}
      aria-hidden="true"
    >
      <div className="glow-orb glow-orb-a" />
      <div className="glow-orb glow-orb-b" />
      <div className="glow-orb glow-orb-c" />
      {data.stars && <PageStarField orbs={data.stars} reduced={reduced} />}
    </div>
  );
});

const ArtistPageGlow = memo(function ArtistPageGlow({
  scene,
  reduced,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
}) {
  const packed = useSlice('ui.artist_hero', (h) => {
    if (!h?.loaded) return null;
    const colors = h.glow.length > 0 ? packList(h.glow) : '';
    const stars = h.hasStar && h.aura ? packList(h.aura.orbs) : '';
    return `${h.hasStar ? 'star' : 'page'}::${colors}::${stars}`;
  });
  const [lvl = 'calm', rawColors = '', rawStars = ''] = packed ? packed.split('::') : [];
  return (
    <PageGlowCanvas
      scene={scene}
      reduced={reduced}
      data={{
        level: packed ? (lvl as GlowLevel) : 'calm',
        colors: unpackList(rawColors),
        stars: unpackList(rawStars),
      }}
    />
  );
});

const UserPageGlow = memo(function UserPageGlow({
  scene,
  reduced,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
}) {
  const packed = useSlice('ui.user_hero', (h) => {
    if (!h?.loaded) return null;
    const colors = h.glow.length > 0 ? packList(h.glow) : '';
    const stars = h.hasStar && h.aura ? packList(h.aura.orbs) : '';
    return `${h.hasStar ? 'star' : 'page'}::${colors}::${stars}`;
  });
  const [lvl = 'calm', rawColors = '', rawStars = ''] = packed ? packed.split('::') : [];
  return (
    <PageGlowCanvas
      scene={scene}
      reduced={reduced}
      data={{
        level: packed ? (lvl as GlowLevel) : 'calm',
        colors: unpackList(rawColors),
        stars: unpackList(rawStars),
      }}
    />
  );
});

const AlbumPageGlow = memo(function AlbumPageGlow({
  scene,
  reduced,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
}) {
  const packed = useSlice('ui.album_hero', (h) => {
    if (!h?.loaded) return null;
    const colors = h.aura ? packList(h.aura.orbs) : '';
    return `${h.hasStar ? 'star' : 'page'}::${colors}`;
  });
  const [lvl = 'calm', rawColors = ''] = packed ? packed.split('::') : [];
  return (
    <PageGlowCanvas
      scene={scene}
      reduced={reduced}
      data={{
        level: packed ? (lvl as GlowLevel) : 'calm',
        colors: unpackList(rawColors),
        stars: null,
      }}
    />
  );
});

const PlaylistPageGlow = memo(function PlaylistPageGlow({
  scene,
  reduced,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
}) {
  const packed = useSlice('ui.playlist_hero', (h) => {
    if (!h?.loaded) return null;
    const cols = h.genres
      .slice(0, 3)
      .map((g) => g.color)
      .filter(Boolean);
    return `page::${packList(cols)}`;
  });
  const [, rawColors = ''] = packed ? packed.split('::') : [];
  return (
    <PageGlowCanvas
      scene={scene}
      reduced={reduced}
      data={{
        level: packed ? 'page' : 'calm',
        colors: unpackList(rawColors),
        stars: null,
      }}
    />
  );
});

const TrackPageGlow = memo(function TrackPageGlow({
  scene,
  reduced,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
}) {
  const packed = useSlice('ui.track_hero', (h) => (h?.loaded ? `page::${packList(h.glow)}` : null));
  const [, rawColors = ''] = packed ? packed.split('::') : [];
  return (
    <PageGlowCanvas
      scene={scene}
      reduced={reduced}
      data={{
        level: packed ? 'page' : 'calm',
        colors: unpackList(rawColors),
        stars: null,
      }}
    />
  );
});

const LibraryPageGlow = memo(function LibraryPageGlow({
  scene,
  reduced,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
}) {
  const rawColors = useSlice('ui.library_hub', (h) => {
    if (!h?.soundprint?.hasData) return null;
    const cols = h.soundprint.spectrum
      .slice(0, 3)
      .map((g) => g.color)
      .filter(Boolean);
    if (cols.length > 0) return packList(cols);
    return h.soundprint.tint ?? null;
  });
  return (
    <PageGlowCanvas
      scene={scene}
      reduced={reduced}
      data={{
        level: 'calm',
        colors: unpackList(rawColors),
        stars: null,
      }}
    />
  );
});

const DiscoverPageGlow = memo(function DiscoverPageGlow({
  scene,
  reduced,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
}) {
  const color = useSlice('ui.discover_atlas', (a) => a?.activeColor ?? null);
  return (
    <PageGlowCanvas
      scene={scene}
      reduced={reduced}
      data={{
        level: color ? 'page' : 'calm',
        colors: color ? [color] : null,
        stars: null,
        noMotion: true,
      }}
    />
  );
});

const CALM_DATA: PageGlowData = { level: 'calm', colors: null, stars: null };
const STAR_PAGE_DATA: PageGlowData = { level: 'page', colors: null, stars: null };

export const PageGlow = memo(function PageGlow() {
  const pathname = usePathname();
  const reduced = useReducedMotion();
  const scene = useSlice('ui.scene_glow', (s) => s, sameGlow);

  if (/^\/artist\//.test(pathname)) {
    return <ArtistPageGlow scene={scene} reduced={reduced} />;
  }
  if (/^\/user\//.test(pathname)) {
    return <UserPageGlow scene={scene} reduced={reduced} />;
  }
  if (/^\/album\//.test(pathname)) {
    return <AlbumPageGlow scene={scene} reduced={reduced} />;
  }
  if (/^\/playlist\//.test(pathname)) {
    return <PlaylistPageGlow scene={scene} reduced={reduced} />;
  }
  if (/^\/track\//.test(pathname)) {
    return <TrackPageGlow scene={scene} reduced={reduced} />;
  }
  if (/^\/library\/?$/.test(pathname)) {
    return <LibraryPageGlow scene={scene} reduced={reduced} />;
  }
  if (/^\/discover\/?$/.test(pathname)) {
    return <DiscoverPageGlow scene={scene} reduced={reduced} />;
  }
  if (/^\/star(?:\/|$)/.test(pathname)) {
    return <PageGlowCanvas scene={scene} reduced={reduced} data={STAR_PAGE_DATA} />;
  }
  return <PageGlowCanvas scene={scene} reduced={reduced} data={CALM_DATA} />;
});

export const AmbientGlow = memo(function AmbientGlow() {
  const reduced = useReducedMotion();
  const scene = useSlice('ui.scene_ambient', (s) => s, sameAmbient);
  const cover = scene?.live && !reduced ? imageProxyUrl(scene.coverRaw, 't500x500') : null;
  if (!cover) return null;
  return (
    <div className="sh-ambient" style={{ backgroundImage: `url(${cover})` }} aria-hidden="true" />
  );
});
