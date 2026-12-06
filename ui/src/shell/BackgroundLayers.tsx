import { type CSSProperties, memo } from 'react';
import { useSlice } from '../core';
import { usePathname } from '../router';
import { imageProxyUrl } from '../ui';
import './BackgroundLayers.css';

function rgbStr(rgb: [number, number, number]): string {
  return `rgb(${rgb[0]} ${rgb[1]} ${rgb[2]})`;
}

type WallView = {
  url: string | null;
  opacity: number;
  dim: number;
  blur: number;
};

function sameWall(a: WallView, b: WallView): boolean {
  return a.url === b.url && a.opacity === b.opacity && a.dim === b.dim && a.blur === b.blur;
}

export const WallpaperLayer = memo(function WallpaperLayer() {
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
  return (
    <div className="sh-wall" aria-hidden="true">
      <img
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
      {wall.dim > 0 && <div className="sh-wall__dim" style={{ opacity: wall.dim }} />}
    </div>
  );
});

type GlowColors = { a: string; b: string; c: string; level: 'calm' | 'off' };

function sameGlow(x: GlowColors, y: GlowColors): boolean {
  return x.a === y.a && x.b === y.b && x.c === y.c && x.level === y.level;
}

export const PageGlow = memo(function PageGlow() {
  const pathname = usePathname();
  const onDiscover = /^\/discover\/?$/.test(pathname);
  const perf = useSlice('themes.look', (l) => l?.perfMode ?? 'beauty');
  const coverTint = useSlice('settings.desktop', (s) => s?.coverTint ?? true);
  const trackGlow = useSlice('ui.track_hero', (h) => (h?.loaded ? (h.glow[0] ?? null) : null));
  const artistGlow = useSlice('ui.artist_hero', (h) =>
    h?.loaded && h.glow.length > 0
      ? `${h.hasStar ? 'star' : 'page'}|${h.glow[0]}|${h.glow[1] ?? h.glow[0]}|${h.glow[2] ?? h.glow[0]}`
      : null,
  );
  const userGlow = useSlice('ui.user_hero', (h) =>
    h?.loaded && h.glow.length > 0
      ? `${h.hasStar ? 'star' : 'page'}|${h.glow[0]}|${h.glow[1] ?? h.glow[0]}|${h.glow[2] ?? h.glow[0]}`
      : null,
  );
  const atlasGlow = useSlice('ui.discover_atlas', (a) =>
    onDiscover ? (a?.activeColor ?? null) : null,
  );
  const colors = useSlice(
    'palette.current',
    (p): GlowColors => {
      const cover = p?.cover;
      if (!cover) {
        return {
          a: 'var(--color-accent)',
          b: 'rgb(var(--info))',
          c: 'var(--color-accent-hover)',
          level: 'calm',
        };
      }
      return {
        a: rgbStr(cover.tintPrimary),
        b: rgbStr(cover.tintSecondary),
        c: rgbStr(cover.primary),
        level: 'calm',
      };
    },
    sameGlow,
  );

  const pageOverride = artistGlow ?? userGlow;
  const parts = pageOverride ? pageOverride.split('|') : null;
  const pageColor = trackGlow ?? atlasGlow;
  const level =
    !coverTint || perf === 'light' ? 'off' : parts ? parts[0] : pageColor ? 'page' : colors.level;
  const style = {
    ['--glow-a' as string]: parts ? parts[1] : (pageColor ?? colors.a),
    ['--glow-b' as string]: parts ? parts[2] : (trackGlow ?? colors.b),
    ['--glow-c' as string]: parts ? parts[3] : colors.c,
  } as CSSProperties;

  return (
    <div
      data-ui="page-glow"
      data-level={level}
      data-animate={perf !== 'light' && !onDiscover ? '' : undefined}
      data-drift={perf === 'beauty' && !onDiscover ? '' : undefined}
      style={style}
      aria-hidden="true"
    >
      <div className="glow-orb glow-orb-a" />
      <div className="glow-orb glow-orb-b" />
      <div className="glow-orb glow-orb-c" />
    </div>
  );
});

export const AmbientGlow = memo(function AmbientGlow() {
  const perf = useSlice('themes.look', (l) => l?.perfMode ?? 'beauty');
  const urn = useSlice('player.now', (n) => n?.track ?? null);
  const cover = useSlice(`track:${urn ?? ''}`, (tr) =>
    urn ? imageProxyUrl(tr?.artwork_url ?? tr?.user.avatar_url, 't500x500') : null,
  );
  if (perf !== 'beauty' || !cover) return null;
  return (
    <div className="sh-ambient" style={{ backgroundImage: `url(${cover})` }} aria-hidden="true" />
  );
});
