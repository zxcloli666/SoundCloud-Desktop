import { memo } from 'react';
import { useSlice } from '../core';
import { imageProxyUrl, SafeImg, useReducedMotion } from '../ui';
import { sameAmbient, sameWall, type WallView } from './backgroundComparators';
import './BackgroundLayers.css';

export { CoverTint } from './CoverTintLayer';
export { PageGlow } from './PageGlowLayer';

const GRAIN_BG =
  "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='140' height='140'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.8' numOctaves='2' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)'/%3E%3C/svg%3E\")";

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

export const AmbientGlow = memo(function AmbientGlow() {
  const reduced = useReducedMotion();
  const scene = useSlice('ui.scene_ambient', (s) => s, sameAmbient);
  const cover = scene?.live && !reduced ? imageProxyUrl(scene.cover_raw, 't500x500') : null;
  if (!cover) return null;
  return (
    <div className="sh-ambient" style={{ backgroundImage: `url(${cover})` }} aria-hidden="true" />
  );
});
