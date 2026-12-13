type IconProps = { size?: number };

function Svg({ size = 16, children }: IconProps & { children: React.ReactNode }) {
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

export function ChevronLeftIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M15 18l-6-6 6-6" />
    </Svg>
  );
}

export function ChevronDownIcon({ size = 14 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M6 9l6 6 6-6" />
    </Svg>
  );
}

export function ArrowUpIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M12 19V5m0 0-6 6m6-6 6 6" />
    </Svg>
  );
}

export function HomeIcon({ size = 17 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5.5v-6.5h-5V21H4a1 1 0 0 1-1-1v-9.5Z" />
    </Svg>
  );
}

export function SearchIcon({ size = 17 }: IconProps) {
  return (
    <Svg size={size}>
      <circle cx="11" cy="11" r="7" />
      <path d="m20 20-3.8-3.8" />
    </Svg>
  );
}

export function CompassIcon({ size = 17 }: IconProps) {
  return (
    <Svg size={size}>
      <circle cx="12" cy="12" r="9" />
      <polygon points="16.2 7.8 14.1 14.1 7.8 16.2 9.9 9.9 16.2 7.8" />
    </Svg>
  );
}

export function LibraryIcon({ size = 17 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M4 5v14M8.5 5v14M13 5v14M17 6l3 13" />
    </Svg>
  );
}

export function MomentsIcon({ size = 17 }: IconProps) {
  return (
    <Svg size={size}>
      <rect x="4" y="9" width="16" height="11" rx="2" />
      <path d="M7 5.5h10M9 2.5h6" />
    </Svg>
  );
}

export function ChatsIcon({ size = 17 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M5 17.5 3 21V6a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v9.5a2 2 0 0 1-2 2H5Z" />
      <path d="M8 9.5h8M8 13h5" />
    </Svg>
  );
}

export function ClockIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 7v5l3 2" />
    </Svg>
  );
}

export function MusicNoteIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M9 18V6l11-2v12" />
      <circle cx="6.5" cy="18" r="2.5" />
      <circle cx="17.5" cy="16" r="2.5" />
    </Svg>
  );
}

export function DiscIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <circle cx="12" cy="12" r="9" />
      <circle cx="12" cy="12" r="2.5" />
    </Svg>
  );
}

export function Disc3Icon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <circle cx="12" cy="12" r="10" />
      <path d="M6 12c0-1.7.7-3.2 1.8-4.2" />
      <circle cx="12" cy="12" r="2" />
      <path d="M18 12c0 1.7-.7 3.2-1.8 4.2" />
    </Svg>
  );
}

export function SunIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2.5v2M12 19.5v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2.5 12h2M19.5 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
    </Svg>
  );
}

export function RefreshIcon({ size = 15 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M20 12a8 8 0 1 1-2.3-5.6L20 8.5" />
      <path d="M20 4v4.5h-4.5" />
    </Svg>
  );
}

export function FullscreenIcon({ size = 14 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5" />
    </Svg>
  );
}

export function MinimizeIcon({ size = 15 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M5 12h14" />
    </Svg>
  );
}

export function MaximizeIcon({ size = 13 }: IconProps) {
  return (
    <Svg size={size}>
      <rect x="4" y="4" width="16" height="16" rx="2" />
    </Svg>
  );
}

export function SidebarToggleIcon({
  size = 17,
  collapsed = false,
}: IconProps & { collapsed?: boolean }) {
  return (
    <Svg size={size}>
      <rect x="3" y="4" width="18" height="16" rx="2" />
      <path d="M9 4v16" />
      {collapsed ? <path d="m13 10 2.5 2-2.5 2" /> : <path d="m15.5 10-2.5 2 2.5 2" />}
    </Svg>
  );
}

export function GlobeIcon({ size = 17 }: IconProps) {
  return (
    <Svg size={size}>
      <circle cx="12" cy="12" r="9" />
      <path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" />
    </Svg>
  );
}

export function EllipsisIcon({ size = 17 }: IconProps) {
  return (
    <Svg size={size}>
      <circle cx="6" cy="12" r="1.2" fill="currentColor" />
      <circle cx="12" cy="12" r="1.2" fill="currentColor" />
      <circle cx="18" cy="12" r="1.2" fill="currentColor" />
    </Svg>
  );
}

export function PinIcon({ size = 14 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M12 17v5M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V17h14v-1.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V6h1a2 2 0 0 0 0-4H8a2 2 0 0 0 0 4h1v4.76Z" />
    </Svg>
  );
}

export function QueueIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M4 6h16M4 12h10M4 18h10M18 11v7m0 0 2.5-2.5M18 18l-2.5-2.5" />
    </Svg>
  );
}

export function LyricsIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="m11 7.601-5.994 8.19a1 1 0 0 0 .1 1.298l.817.818a1 1 0 0 0 1.314.087L15.09 12" />
      <path d="M16.5 21.174C15.5 20.5 14.372 20 13 20c-2.058 0-3.928 2.356-6 2-2.072-.356-2.775-3.369-1.5-4.5" />
      <circle cx="16" cy="7" r="5" />
    </Svg>
  );
}

export function SlidersIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M2 14h4M10 8h4M18 16h4" />
    </Svg>
  );
}

export function UsersIcon({ size = 16 }: IconProps) {
  return (
    <Svg size={size}>
      <circle cx="9" cy="8" r="3.5" />
      <path d="M2.5 19.5c.8-3 3.2-4.5 6.5-4.5s5.7 1.5 6.5 4.5" />
      <circle cx="17" cy="9" r="2.5" />
      <path d="M17.5 15c2 .4 3.4 1.6 4 4" />
    </Svg>
  );
}

export function ActivityIcon({ size = 14 }: IconProps) {
  return (
    <Svg size={size}>
      <path d="M3 12h4l2.5-7 5 14 2.5-7H21" />
    </Svg>
  );
}
