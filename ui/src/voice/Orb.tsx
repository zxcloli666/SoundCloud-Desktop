import { memo, useRef } from 'react';
import { useSlice } from '../core';
import { VxAlert, VxMic, VxMicOff } from './icons';
import { useLevelDrive } from './level';
import './voice.css';

export type OrbMode = 'off' | 'idle' | 'listening' | 'thinking' | 'speaking' | 'error';

function coreBackground(mode: OrbMode, tone: string): string {
  if (mode === 'off') {
    return 'linear-gradient(160deg, rgb(var(--ink) / 0.12), rgb(var(--ink) / 0.04))';
  }
  return `radial-gradient(120% 120% at 30% 18%, color-mix(in srgb, ${tone} 70%, #fff) 0%, ${tone} 46%, color-mix(in srgb, ${tone} 52%, #000) 100%)`;
}

export const Orb = memo(function Orb({
  size,
  mode,
  input,
  label,
  onClick,
}: {
  size: number;
  mode: OrbMode;
  input?: string | null;
  label: string;
  onClick?: () => void;
}) {
  const perf = useSlice('settings.desktop', (s) => s?.perf_mode ?? 'beauty');
  const rootRef = useRef<HTMLDivElement>(null);
  useLevelDrive(rootRef, input, mode === 'listening');

  const tone = mode === 'error' ? 'rgb(var(--bad))' : 'var(--color-accent)';
  const lit = mode !== 'off';
  const live = mode === 'listening' || mode === 'thinking' || mode === 'speaking';
  const iconSize = Math.max(12, Math.round(size * 0.2));
  const bloomBlur =
    perf === 'light' ? 0 : perf === 'medium' ? Math.round(size * 0.14) : Math.round(size * 0.22);

  return (
    <div
      ref={rootRef}
      data-ui="voice-orb"
      data-mode={mode}
      className="vx-orb"
      style={{ width: size, height: size }}
    >
      {perf !== 'light' && lit && (
        <span
          aria-hidden="true"
          className="vx-orb__bloom"
          style={{
            inset: -size * 0.3,
            background: `radial-gradient(circle, ${tone} 0%, transparent 62%)`,
            opacity: live ? 0.55 : 0.4,
            filter: `blur(${bloomBlur}px)`,
            animation:
              perf === 'beauty' && mode === 'idle'
                ? 'vx-breathe 5s ease-in-out infinite'
                : undefined,
          }}
        />
      )}
      <span
        aria-hidden="true"
        className="vx-orb__outer"
        style={{
          border: `1px solid ${lit ? tone : 'rgb(var(--ink) / 0.12)'}`,
          opacity: live ? 0.75 : 0.28,
        }}
      />
      <span
        aria-hidden="true"
        className="vx-orb__mid"
        style={{
          background: lit
            ? `color-mix(in srgb, ${tone} 16%, transparent)`
            : 'rgb(var(--ink) / 0.03)',
          border: `0.5px solid ${lit ? `color-mix(in srgb, ${tone} 40%, transparent)` : 'rgb(var(--ink) / 0.1)'}`,
        }}
      />
      {mode === 'thinking' && (
        <span
          aria-hidden="true"
          className="vx-orb__spin"
          style={{
            background: `conic-gradient(from 0deg, transparent 0deg, ${tone} 90deg, transparent 200deg)`,
          }}
        />
      )}
      {mode === 'speaking' &&
        [0, 1].map((i) => (
          <span
            key={i}
            aria-hidden="true"
            className="vx-orb__ripple"
            style={{
              border: `1.5px solid ${tone}`,
              animation: `vx-ripple 1.8s var(--ease-apple) ${i * 0.9}s infinite`,
            }}
          />
        ))}
      <button
        type="button"
        aria-label={label}
        disabled={!onClick}
        onClick={onClick}
        className={onClick ? 'vx-orb__core' : 'vx-orb__core is-static'}
        style={{
          background: coreBackground(mode, tone),
          color: mode === 'off' ? 'rgb(var(--ink) / 0.45)' : 'var(--color-accent-contrast)',
          boxShadow: lit ? `0 8px 24px -6px ${tone}` : undefined,
        }}
      >
        {lit && <span aria-hidden="true" className="vx-orb__gloss" />}
        <span className="vx-orb__icon">
          {mode === 'off' ? (
            <VxMicOff size={iconSize} />
          ) : mode === 'error' ? (
            <VxAlert size={iconSize} />
          ) : (
            <VxMic size={iconSize} />
          )}
        </span>
      </button>
    </div>
  );
});
