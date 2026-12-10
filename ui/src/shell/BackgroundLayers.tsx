import { type CSSProperties, memo } from 'react';
import { useSlice } from '../core';
import type { AmbientSceneView, GlowSceneView } from '../core/gen/rpc';
import { usePathname } from '../router';
import { imageProxyUrl, SafeImg, useReducedMotion } from '../ui';
import './BackgroundLayers.css';

type WallView = {
  url: string | null;
  opacity: number;
  dim: number;
  blur: number;
};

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

function sameAmbient(a: AmbientSceneView | undefined, b: AmbientSceneView | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.live === b.live && a.animate === b.animate && a.coverRaw === b.coverRaw;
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
      {wall.dim > 0 && <div className="sh-wall__dim" style={{ opacity: wall.dim }} />}
    </div>
  );
});

export const PageGlow = memo(function PageGlow() {
  const pathname = usePathname();
  const onDiscover = /^\/discover\/?$/.test(pathname);
  const reduced = useReducedMotion();
  const scene = useSlice('ui.scene_glow', (s) => s, sameGlow);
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

  const pageOverride = artistGlow ?? userGlow;
  const parts = pageOverride ? pageOverride.split('|') : null;
  const pageColor = trackGlow ?? atlasGlow;
  const live = scene?.live ?? false;
  const animate = (scene?.animate ?? true) && !reduced && !onDiscover;
  const drift = (scene?.drift ?? true) && !reduced && !onDiscover;
  const level = !live ? 'off' : parts ? parts[0] : pageColor ? 'page' : 'calm';
  const style = {
    ['--glow-a' as string]: parts ? parts[1] : (pageColor ?? scene?.a ?? 'var(--color-accent)'),
    ['--glow-b' as string]: parts ? parts[2] : (trackGlow ?? scene?.b ?? 'rgb(var(--info))'),
    ['--glow-c' as string]: parts ? parts[3] : (scene?.c ?? 'var(--color-accent-hover)'),
  } as CSSProperties;

  return (
    <div
      data-ui="page-glow"
      data-level={level}
      data-animate={animate ? '' : undefined}
      data-drift={drift ? '' : undefined}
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
  const reduced = useReducedMotion();
  const scene = useSlice('ui.scene_ambient', (s) => s, sameAmbient);
  const cover = scene?.live && !reduced ? imageProxyUrl(scene.coverRaw, 't500x500') : null;
  if (!cover) return null;
  return (
    <div className="sh-ambient" style={{ backgroundImage: `url(${cover})` }} aria-hidden="true" />
  );
});
