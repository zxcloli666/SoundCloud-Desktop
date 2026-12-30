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

export function ChevronUpIcon({ size = 14 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="m18 15-6-6-6 6" />
    </Svg>
  );
}

export function SparklesIcon({ size = 15 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="m12 3-1.6 4.4L6 9l4.4 1.6L12 15l1.6-4.4L18 9l-4.4-1.6L12 3Z" />
      <path d="M5 17l.8 2.2L8 20l-2.2.8L5 23l-.8-2.2L2 20l2.2-.8L5 17Z" />
    </Svg>
  );
}

export function LockIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <rect x="4" y="11" width="16" height="10" rx="2" />
      <path d="M8 11V7a4 4 0 0 1 8 0v4" />
    </Svg>
  );
}

export function AudioLinesIcon({ size = 14 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M4 10v4M8 7v10M12 4v16M16 8v8M20 11v2" />
    </Svg>
  );
}

export function ListPlusIcon({ size = 15 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M4 5.2 9.2 8.5 4 11.8V5.2Z" fill="currentColor" stroke="none" />
      <path d="M12 6.5h8M12 11h8M4 16h9" />
      <path d="M18 14v6M15 17h6" />
    </Svg>
  );
}

export function FilmIcon({ size = 12 }: IconProps) {
  return (
    <Svg size={size}>
      <rect x="3" y="5" width="18" height="14" rx="2" />
      <path d="M7 5v14M17 5v14M3 10h4M17 10h4M3 14h4M17 14h4" />
    </Svg>
  );
}
