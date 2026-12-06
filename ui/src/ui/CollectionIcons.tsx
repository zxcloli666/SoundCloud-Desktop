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

export function PencilIcon({ size = 15 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z" />
      <path d="m15 5 4 4" />
    </Svg>
  );
}

export function ImagePlusIcon({ size = 15 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M16 5h6M19 2v6" />
      <path d="M21 11.5V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h7.5" />
      <path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21" />
      <circle cx="9" cy="9" r="2" />
    </Svg>
  );
}

export function CopyIcon({ size = 15 }: IconProps) {
  return (
    <Svg size={size}>
      <rect width="14" height="14" x="8" y="8" rx="2" ry="2" />
      <path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" />
    </Svg>
  );
}

export function CalendarIcon({ size = 13 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M8 2v4M16 2v4" />
      <rect width="18" height="18" x="3" y="4" rx="2" />
      <path d="M3 10h18" />
    </Svg>
  );
}

export function HashIcon({ size = 13 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M4 9h16M4 15h16M10 3 8 21M16 3l-2 18" />
    </Svg>
  );
}

export function FolderInputIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M2 9V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-1" />
      <path d="M2 13h10M9 10l3 3-3 3" />
    </Svg>
  );
}

export function FolderOpenIcon({ size = 14 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2" />
    </Svg>
  );
}

export function SendIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11Z" />
      <path d="m21.854 2.147-10.94 10.939" />
    </Svg>
  );
}

export function PlusIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M5 12h14M12 5v14" />
    </Svg>
  );
}

export function ArrowDownAzIcon({ size = 14 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="m3 16 4 4 4-4M7 20V4" />
      <path d="M20 8h-5M15 10V6.5a2.5 2.5 0 0 1 5 0V10" />
      <path d="M15 14h5l-5 6h5" />
    </Svg>
  );
}

export function ZoomInIcon({ size = 15 }: IconProps) {
  return (
    <Svg size={size}>
      <circle cx="11" cy="11" r="8" />
      <path d="m21 21-4.3-4.3M11 8v6M8 11h6" />
    </Svg>
  );
}

export function ZoomOutIcon({ size = 15 }: IconProps) {
  return (
    <Svg size={size}>
      <circle cx="11" cy="11" r="8" />
      <path d="m21 21-4.3-4.3M8 11h6" />
    </Svg>
  );
}

export function ArrowUpToLineIcon({ size = 14 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M5 3h14M18 13l-6-6-6 6M12 7v14" />
    </Svg>
  );
}

export function ArrowDownToLineIcon({ size = 15 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M12 17V3M6 11l6 6 6-6M19 21H5" />
    </Svg>
  );
}

export function CircleCheckIcon({ size = 24 }: IconProps) {
  return (
    <Svg size={size}>
      <circle cx="12" cy="12" r="10" />
      <path d="m9 12 2 2 4-4" />
    </Svg>
  );
}

export function TriangleAlertIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z" />
      <path d="M12 9v4M12 17h.01" />
    </Svg>
  );
}
