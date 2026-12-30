type IconProps = { size?: number };

export function PrevIcon({ size = 14 }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
      <path d="M3.5 3.5a.75.75 0 0 1 1.5 0v9a.75.75 0 0 1-1.5 0v-9Zm2.9 4.5 6.3 4.2a.75.75 0 0 0 1.17-.62V4.42a.75.75 0 0 0-1.17-.62L6.4 8Z" />
    </svg>
  );
}

export function NextIcon({ size = 14 }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
      <path d="M12.5 3.5a.75.75 0 0 0-1.5 0v9a.75.75 0 0 0 1.5 0v-9Zm-2.9 4.5-6.3 4.2a.75.75 0 0 1-1.17-.62V4.42a.75.75 0 0 1 1.17-.62L9.6 8Z" />
    </svg>
  );
}

export function PlayIcon({ size = 14 }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
      <path d="M4.6 3.1a.8.8 0 0 1 1.22-.68l7.6 4.9a.8.8 0 0 1 0 1.36l-7.6 4.9A.8.8 0 0 1 4.6 12.9V3.1Z" />
    </svg>
  );
}

export function PauseIcon({ size = 14 }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
      <rect x="3.5" y="2.8" width="3.2" height="10.4" rx="1" />
      <rect x="9.3" y="2.8" width="3.2" height="10.4" rx="1" />
    </svg>
  );
}

export function HeartIcon({ size = 14, filled = false }: IconProps & { filled?: boolean }) {
  return filled ? (
    <svg width={size} height={size} viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
      <path d="M8 13.7s-5.5-3.5-5.5-7.3A3.2 3.2 0 0 1 8 4.3a3.2 3.2 0 0 1 5.5 2.1c0 3.8-5.5 7.3-5.5 7.3Z" />
    </svg>
  ) : (
    <svg
      width={size}
      height={size}
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      aria-hidden="true"
    >
      <path d="M8 13.5s-5.3-3.4-5.3-7.1A3.1 3.1 0 0 1 8 4.4a3.1 3.1 0 0 1 5.3 2c0 3.7-5.3 7.1-5.3 7.1Z" />
    </svg>
  );
}

export function DislikeIcon({ size = 14 }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.4"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M10.8 2.5H4.9a1.4 1.4 0 0 0-1.36 1.07l-.9 3.7A1.4 1.4 0 0 0 4 9h2.7l-.5 3.1a1.1 1.1 0 0 0 1.98.82L10.8 9.2V2.5Z" />
      <path d="M10.8 2.5h1.9a.8.8 0 0 1 .8.8v5.1a.8.8 0 0 1-.8.8h-1.9" />
    </svg>
  );
}

export function PlaylistAddIcon({ size = 14 }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.45"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M2.2 3.8h7.8M2.2 7.2h5.2" />
      <path d="M7.8 11.4V6.4l4.4-1v4.4" />
      <circle cx="6.2" cy="11.8" r="1.6" />
      <path d="M12.2 9.4v4.4M10 11.6h4.4" />
    </svg>
  );
}

export function ShuffleIcon({ size = 14 }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.45"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M2.2 4.5h2.2c1.2 0 2 .6 2.7 1.7l1.8 3.6c.7 1.1 1.5 1.7 2.7 1.7h2.2" />
      <path d="M11.8 9.7 13.8 11.5 11.8 13.3" />
      <path d="M2.2 11.5h2.2c1 0 1.8-.4 2.4-1.2M9.2 5.7c.6-.8 1.4-1.2 2.4-1.2h2.2" />
      <path d="M11.8 2.7 13.8 4.5 11.8 6.3" />
    </svg>
  );
}

export function RepeatIcon({ size = 14, one = false }: IconProps & { one?: boolean }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.45"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M11.2 2.4 13.2 4.3 11.2 6.2" />
      <path d="M3 7.5V6.3a2 2 0 0 1 2-2h8" />
      <path d="M4.8 13.6 2.8 11.7 4.8 9.8" />
      <path d="M13 8.5v1.2a2 2 0 0 1-2 2H3" />
      {one && <path d="M8.1 6.5v3" strokeWidth="1.6" />}
    </svg>
  );
}

export function VolumeIcon({ size = 14, level = 50 }: IconProps & { level?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.45"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M2.5 6.3h2.4l3-2.5v8.4l-3-2.5H2.5V6.3Z" fill="currentColor" stroke="none" />
      {level <= 0 ? (
        <path d="M10.4 6.2 13.6 9.8M13.6 6.2 10.4 9.8" />
      ) : (
        <>
          <path d="M10.4 6.1a2.6 2.6 0 0 1 0 3.8" />
          {level > 45 && <path d="M12.2 4.3a5.1 5.1 0 0 1 0 7.4" />}
        </>
      )}
    </svg>
  );
}
