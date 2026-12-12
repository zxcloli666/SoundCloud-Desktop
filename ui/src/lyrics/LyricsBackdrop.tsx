import { memo } from 'react';
import { useSlice } from '../core';
import { imageProxyUrl, SafeImg, usePerfGates } from '../ui';
import './LyricsBackdrop.css';

const FALLBACK_RGB: [number, number, number] = [255, 85, 0];

function sameRgb(a: [number, number, number], b: [number, number, number]): boolean {
  return a[0] === b[0] && a[1] === b[1] && a[2] === b[2];
}

export const LyricsBackdrop = memo(function LyricsBackdrop({
  coverRaw,
}: {
  coverRaw: string | null;
}) {
  const gates = usePerfGates();
  const wallpaperUrl = useSlice('wallpaper.state', (w) => w?.url ?? null);
  const color = useSlice(
    'palette.current',
    (p): [number, number, number] => p?.cover?.average ?? FALLBACK_RGB,
    sameRgb,
  );

  const artwork500 = imageProxyUrl(coverRaw, 't500x500');
  const blur = gates.blur(wallpaperUrl ? 52 : 72);
  const [r, g, b] = color;

  const fallbackLayer = (
    <div
      className="ly-backdrop__layer"
      style={{
        background: `radial-gradient(ellipse at 25% 50%, rgba(${r},${g},${b},0.2) 0%, transparent 60%), radial-gradient(ellipse at 75% 70%, rgba(${r},${g},${b},0.12) 0%, transparent 50%)`,
      }}
    />
  );

  return (
    <div data-ui="lyrics-backdrop" className="ly-backdrop" aria-hidden="true">
      {wallpaperUrl ? (
        <SafeImg
          src={wallpaperUrl}
          alt=""
          draggable={false}
          className="ly-backdrop__wall"
          style={{ filter: blur > 0 ? `blur(${blur}px) saturate(1.12)` : undefined }}
          fallback={fallbackLayer}
        />
      ) : artwork500 && blur > 0 ? (
        <SafeImg
          src={artwork500}
          alt=""
          loading="eager"
          decoding="async"
          draggable={false}
          className="ly-backdrop__art"
          style={{ filter: `blur(${blur}px) saturate(1.2)` }}
          fallback={fallbackLayer}
        />
      ) : (
        fallbackLayer
      )}

      <div
        className="ly-backdrop__layer"
        style={{
          background: `radial-gradient(60% 55% at 26% 28%, rgba(${r},${g},${b},0.30) 0%, transparent 60%), radial-gradient(55% 55% at 80% 78%, rgba(${r},${g},${b},0.18) 0%, transparent 60%)`,
        }}
      />

      <div
        className="ly-backdrop__layer"
        style={{
          background: wallpaperUrl
            ? 'linear-gradient(180deg, rgb(var(--paper) / 0.42) 0%, rgb(var(--paper) / 0.5) 46%, rgb(var(--paper) / 0.72) 100%)'
            : 'linear-gradient(180deg, rgb(var(--paper) / 0.3) 0%, rgb(var(--paper) / 0.56) 48%, rgb(var(--paper) / 0.84) 100%)',
        }}
      />
    </div>
  );
});
