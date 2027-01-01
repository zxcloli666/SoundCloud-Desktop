import { memo } from 'react';

export function StudioMarkIcon({ size = 17 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.9"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M3 13h3.2l2.3-6.5 3.4 11 2.9-7.5 1.9 3H21" />
      <circle cx="18.5" cy="6.5" r="2" fill="currentColor" stroke="none" />
    </svg>
  );
}

const WAVE_BARS = [
  { x: 18, h: 14 },
  { x: 30, h: 24 },
  { x: 42, h: 34 },
  { x: 54, h: 28 },
  { x: 66, h: 42 },
  { x: 78, h: 36 },
  { x: 90, h: 46 },
  { x: 102, h: 32 },
  { x: 114, h: 38 },
  { x: 126, h: 26 },
  { x: 138, h: 30 },
  { x: 150, h: 22 },
  { x: 162, h: 25 },
  { x: 174, h: 18 },
  { x: 186, h: 21 },
  { x: 198, h: 15 },
  { x: 210, h: 17 },
  { x: 222, h: 12 },
] as const;

export const StudioWaveArt = memo(function StudioWaveArt({
  variant,
}: {
  variant: 'home' | 'profile';
}) {
  const fillId = `sc-studio-fill-${variant}`;
  const strokeId = `sc-studio-stroke-${variant}`;

  return (
    <svg
      className="sc-studio-card__art"
      viewBox="0 0 248 92"
      fill="none"
      preserveAspectRatio="xMaxYMid slice"
      aria-hidden="true"
    >
      <defs>
        <linearGradient id={fillId} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor="var(--color-accent)" stopOpacity="0.32" />
          <stop offset="100%" stopColor="var(--color-accent)" stopOpacity="0" />
        </linearGradient>
        <linearGradient id={strokeId} x1="0" y1="0" x2="1" y2="0">
          <stop offset="0%" stopColor="var(--color-accent)" stopOpacity="0.1" />
          <stop offset="45%" stopColor="var(--color-accent)" stopOpacity="0.85" />
          <stop offset="100%" stopColor="var(--color-accent-hover)" stopOpacity="0.35" />
        </linearGradient>
      </defs>
      <g opacity="0.24">
        {WAVE_BARS.map((bar) => (
          <rect
            key={bar.x}
            x={bar.x}
            y={82 - bar.h}
            width="4"
            height={bar.h}
            rx="2"
            fill="currentColor"
          />
        ))}
      </g>
      <path
        d="M8 72 C 42 54, 62 24, 96 28 C 128 32, 146 50, 182 44 C 206 40, 224 48, 244 54 L 244 88 L 8 88 Z"
        fill={`url(#${fillId})`}
      />
      <path
        d="M8 72 C 42 54, 62 24, 96 28 C 128 32, 146 50, 182 44 C 206 40, 224 48, 244 54"
        stroke={`url(#${strokeId})`}
        strokeWidth="2"
        strokeLinecap="round"
      />
      <circle cx="96" cy="28" r="3.5" fill="var(--color-accent)" />
      <circle cx="96" cy="28" r="8" fill="var(--color-accent)" opacity="0.18" />
      <circle cx="182" cy="44" r="2.5" fill="var(--color-accent-hover)" opacity="0.85" />
    </svg>
  );
});
