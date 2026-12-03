import type { ReactNode } from 'react';

type IconProps = { size?: number };

function Svg({ size = 16, children }: IconProps & { children: ReactNode }) {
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
      {children}
    </svg>
  );
}

export function BookmarkIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M6 4a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v17l-6-4-6 4V4Z" />
    </Svg>
  );
}

export function ListMusicIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M4 6h12M4 11h8M4 16h8M17 16V8l4-1v8" />
      <circle cx="15" cy="17" r="2" />
    </Svg>
  );
}

export function HardDriveIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M22 12H2M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11Z" />
      <path d="M6 16h.01M10 16h.01" />
    </Svg>
  );
}

export function ArrowUpDownIcon({ size = 15 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="m7 4-3 3 3 3M4 7h12M17 20l3-3-3-3M20 17H8" />
    </Svg>
  );
}

export function GripIcon({ size = 14 }: IconProps) {
  return (
    <Svg size={size}>
      <circle cx="9" cy="6" r="1.1" fill="currentColor" stroke="none" />
      <circle cx="15" cy="6" r="1.1" fill="currentColor" stroke="none" />
      <circle cx="9" cy="12" r="1.1" fill="currentColor" stroke="none" />
      <circle cx="15" cy="12" r="1.1" fill="currentColor" stroke="none" />
      <circle cx="9" cy="18" r="1.1" fill="currentColor" stroke="none" />
      <circle cx="15" cy="18" r="1.1" fill="currentColor" stroke="none" />
    </Svg>
  );
}

export function ChartBarIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M5 20v-7M10 20V5M15 20v-10M20 20v-4" />
    </Svg>
  );
}

export function HeadphonesIcon({ size = 12 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M3 18v-6a9 9 0 0 1 18 0v6" />
      <path d="M21 19a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h3v5ZM3 19a2 2 0 0 0 2 2h1a2 2 0 0 0 2-2v-3a2 2 0 0 0-2-2H3v5Z" />
    </Svg>
  );
}

export function CrownIcon({ size = 14 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="m3 18 1.5-10 4.5 4 3-6 3 6 4.5-4L21 18H3Z" />
    </Svg>
  );
}

export function RotateCcwIcon({ size = 14 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M3 12a9 9 0 1 0 3-6.7L3 8" />
      <path d="M3 3v5h5" />
    </Svg>
  );
}

export function WifiOffIcon({ size = 20 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="m2 2 20 20M8.5 16.5a5 5 0 0 1 7 0M5 12.85a10 10 0 0 1 5.17-2.69M19 12.85a10 10 0 0 0-2-1.56M2 8.82a15 15 0 0 1 4.17-2.65M10.66 5c4.01-.36 8.14.9 11.34 3.76M12 20h.01" />
    </Svg>
  );
}

export function SunriseIcon({ size = 15 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M12 3v5M4.9 10.9l1.4 1.4M19.1 10.9l-1.4 1.4M2 18h20M8 18a4 4 0 0 1 8 0" />
    </Svg>
  );
}

export function SunsetIcon({ size = 15 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M12 10V3m0 7-3-3m3 3 3-3M2 18h20M8 18a4 4 0 0 1 8 0" />
    </Svg>
  );
}

export function TrashIcon({ size = 14 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14" />
    </Svg>
  );
}
