import type { ReactNode } from 'react';

type IconProps = { size?: number };

function Svg({ size = 14, children }: IconProps & { children: ReactNode }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {children}
    </svg>
  );
}

export function GaugeIcon({ size }: IconProps) {
  return (
    <Svg size={size}>
      <path d="m12 14 4-4M3.34 19a10 10 0 1 1 17.32 0" />
    </Svg>
  );
}

export function ShrinkIcon({ size }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M4 14h6v6M20 10h-6V4M14 10l7-7M3 21l7-7" />
    </Svg>
  );
}

export function LoopAbIcon({ size }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M8 4H6a1 1 0 0 0-1 1v14a1 1 0 0 0 1 1h2M16 4h2a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1h-2" />
      <path d="M14.5 10.5a3 3 0 1 0 .4 4M15 8v3h-3" />
    </Svg>
  );
}

export function FileDownIcon({ size }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" />
      <path d="M14 2v4a2 2 0 0 0 2 2h4M12 18v-6M9 15l3 3 3-3" />
    </Svg>
  );
}

export function BookmarkMarkIcon({ size, filled = false }: IconProps & { filled?: boolean }) {
  return (
    <svg
      width={size ?? 12}
      height={size ?? 12}
      viewBox="0 0 24 24"
      fill={filled ? 'currentColor' : 'none'}
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M6 4a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v17l-6-4-6 4V4Z" />
    </svg>
  );
}
