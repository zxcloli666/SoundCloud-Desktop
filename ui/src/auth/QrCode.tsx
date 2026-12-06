import { type CSSProperties, memo, useEffect, useMemo, useRef } from 'react';
import { useSlice } from '../core';
import type { QrMatrix } from '../core/gen/rpc';
import './QrCode.css';

const QUIET_ZONE_PX = 24;

function lighten(hex: string, amount: number): string {
  const m = hex.replace('#', '').match(/.{2}/g);
  if (!m || m.length < 3) return hex;
  const r = Number.parseInt(m[0] ?? '0', 16);
  const g = Number.parseInt(m[1] ?? '0', 16);
  const b = Number.parseInt(m[2] ?? '0', 16);
  const mix = (c: number) => Math.round(c + (255 - c) * amount);
  return `#${[mix(r), mix(g), mix(b)].map((v) => v.toString(16).padStart(2, '0')).join('')}`;
}

function hexToRgba(hex: string, alpha: number): string {
  const m = hex.replace('#', '').match(/.{2}/g);
  if (!m || m.length < 3) return `rgb(var(--ink) / ${alpha})`;
  const r = Number.parseInt(m[0] ?? '0', 16);
  const g = Number.parseInt(m[1] ?? '0', 16);
  const b = Number.parseInt(m[2] ?? '0', 16);
  return `rgba(${r},${g},${b},${alpha})`;
}

export const QrCode = memo(function QrCode({
  matrix,
  size = 260,
  margin = QUIET_ZONE_PX,
}: {
  matrix: QrMatrix;
  size?: number;
  margin?: number;
}) {
  const accent = useSlice('themes.look', (l) => l?.accent ?? '#ff5500');
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  const accentLight = useMemo(() => lighten(accent, 0.35), [accent]);
  const accentSoft = useMemo(() => hexToRgba(accent, 0.55), [accent]);
  const accentGlow = useMemo(() => hexToRgba(accent, 0.45), [accent]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas || matrix.size === 0) return;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const px = Math.round(size * dpr);
    canvas.width = px;
    canvas.height = px;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    ctx.fillStyle = '#ffffff';
    ctx.fillRect(0, 0, px, px);

    const pad = Math.round(margin * dpr);
    const area = px - pad * 2;
    const cell = area / matrix.size;
    ctx.fillStyle = '#000000';
    for (let row = 0; row < matrix.size; row += 1) {
      const base = row * matrix.size;
      for (let col = 0; col < matrix.size; col += 1) {
        if (matrix.dark.charCodeAt(base + col) === 49) {
          const x = Math.floor(pad + col * cell);
          const y = Math.floor(pad + row * cell);
          const w = Math.ceil(pad + (col + 1) * cell) - x;
          const h = Math.ceil(pad + (row + 1) * cell) - y;
          ctx.fillRect(x, y, w, h);
        }
      }
    }
  }, [matrix, size, margin]);

  const frameSize = size + 56;
  const vars = {
    '--qr-accent': accent,
    '--qr-accent-light': accentLight,
    '--qr-accent-soft': accentSoft,
    '--qr-accent-glow': accentGlow,
    width: frameSize,
    height: frameSize,
  } as CSSProperties;

  return (
    <div className="qr-shell" style={vars}>
      <div className="qr-aurora" aria-hidden="true" />
      <div className="qr-rim">
        <div className="qr-frame">
          <div className="qr-mesh" aria-hidden="true" />
          <div className="qr-specular" aria-hidden="true" />
          <div className="qr-canvas">
            <canvas ref={canvasRef} style={{ width: size, height: size }} />
          </div>
        </div>
      </div>
    </div>
  );
});
