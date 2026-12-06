import { memo, type ReactNode } from 'react';

type IconProps = { size?: number; className?: string; filled?: boolean };

function Svg({
  size = 16,
  className,
  strokeWidth = 1.9,
  children,
}: {
  size?: number;
  className?: string;
  strokeWidth?: number;
  children: ReactNode;
}) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={strokeWidth}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      className={className}
    >
      {children}
    </svg>
  );
}

export const VxMic = memo(({ size = 16, className }: IconProps) => (
  <Svg size={size} className={className} strokeWidth={2.1}>
    <rect x="9" y="2" width="6" height="12" rx="3" />
    <path d="M5 10v2a7 7 0 0 0 14 0v-2M12 19v3M8 22h8" />
  </Svg>
));

export const VxMicOff = memo(({ size = 16, className }: IconProps) => (
  <Svg size={size} className={className} strokeWidth={2.1}>
    <path d="M2 2l20 20M18.89 13.23A7.12 7.12 0 0 0 19 12v-2M5 10v2a7 7 0 0 0 12 5M15 9.34V5a3 3 0 0 0-5.68-1.33M9 9v3a3 3 0 0 0 5.12 2.12M12 19v3M8 22h8" />
  </Svg>
));

export const VxAlert = memo(({ size = 16, className }: IconProps) => (
  <Svg size={size} className={className}>
    <circle cx="12" cy="12" r="10" />
    <path d="M12 8v4M12 16h.01" />
  </Svg>
));

export const VxStop = memo(({ size = 12, className }: IconProps) => (
  <Svg size={size} className={className}>
    <rect x="5" y="5" width="14" height="14" rx="2.5" fill="currentColor" stroke="none" />
  </Svg>
));

export const VxUndo = memo(({ size = 12, className }: IconProps) => (
  <Svg size={size} className={className} strokeWidth={2}>
    <path d="M9 14 4 9l5-5" />
    <path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11" />
  </Svg>
));

export const VxEar = memo(({ size = 12, className }: IconProps) => (
  <Svg size={size} className={className}>
    <path d="M6 8.5a6.5 6.5 0 1 1 13 0c0 6-6 6-6 10a3.5 3.5 0 1 1-7 0" />
    <path d="M15 8.5a2.5 2.5 0 0 0-5 0v1a2 2 0 1 1 0 4" />
  </Svg>
));

export const VxSearchX = memo(({ size = 17, className }: IconProps) => (
  <Svg size={size} className={className}>
    <circle cx="11" cy="11" r="8" />
    <path d="m21 21-4.3-4.3M8.5 8.5l5 5M13.5 8.5l-5 5" />
  </Svg>
));

export const VxWand = memo(({ size = 12, className }: IconProps) => (
  <Svg size={size} className={className}>
    <path d="m21.64 3.64-1.28-1.28a1.21 1.21 0 0 0-1.72 0L2.36 18.64a1.21 1.21 0 0 0 0 1.72l1.28 1.28a1.2 1.2 0 0 0 1.72 0L21.64 5.36a1.2 1.2 0 0 0 0-1.72" />
    <path d="m14 7 3 3M5 6v4M3 8h4M19 14v4M17 16h4" />
  </Svg>
));

export const VxDrive = memo(({ size = 15, className }: IconProps) => (
  <Svg size={size} className={className}>
    <path d="M22 12H2M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z" />
    <path d="M6 16h.01M10 16h.01" />
  </Svg>
));

export const VxChat = memo(({ size = 12, className }: IconProps) => (
  <Svg size={size} className={className}>
    <path d="M7.9 20A9 9 0 1 0 4 16.1L2 22Z" />
  </Svg>
));

export const VxFastForward = memo(({ size = 14, className }: IconProps) => (
  <Svg size={size} className={className}>
    <polygon points="13 19 22 12 13 5 13 19" />
    <polygon points="2 19 11 12 2 5 2 19" />
  </Svg>
));

export const VxRewind = memo(({ size = 14, className }: IconProps) => (
  <Svg size={size} className={className}>
    <polygon points="11 19 2 12 11 5 11 19" />
    <polygon points="22 19 13 12 22 5 22 19" />
  </Svg>
));

export const VxGauge = memo(({ size = 14, className }: IconProps) => (
  <Svg size={size} className={className}>
    <path d="m12 14 4-4" />
    <path d="M3.34 19a10 10 0 1 1 17.32 0" />
  </Svg>
));

export const VxBrain = memo(({ size = 14, className }: IconProps) => (
  <Svg size={size} className={className}>
    <path d="M12 5a3 3 0 1 0-5.997.125 4 4 0 0 0-2.526 5.77 4 4 0 0 0 .556 6.588A4 4 0 1 0 12 18Z" />
    <path d="M12 5a3 3 0 1 1 5.997.125 4 4 0 0 1 2.526 5.77 4 4 0 0 1-.556 6.588A4 4 0 1 1 12 18Z" />
  </Svg>
));

export const VxEraser = memo(({ size = 14, className }: IconProps) => (
  <Svg size={size} className={className}>
    <path d="m7 21-4.3-4.3c-1-1-1-2.5 0-3.4l9.6-9.6c1-1 2.5-1 3.4 0l5.6 5.6c1 1 1 2.5 0 3.4L13 21" />
    <path d="M22 21H7M5 11l9 9" />
  </Svg>
));

export const VxRadio = memo(({ size = 14, className }: IconProps) => (
  <Svg size={size} className={className}>
    <path d="M4.9 19.1C1 15.2 1 8.8 4.9 4.9M7.8 16.2c-2.3-2.3-2.3-6.1 0-8.5" />
    <circle cx="12" cy="12" r="2" />
    <path d="M16.2 7.8c2.3 2.3 2.3 6.1 0 8.5M19.1 4.9C23 8.8 23 15.1 19.1 19" />
  </Svg>
));

export const VxCompass = memo(({ size = 14, className }: IconProps) => (
  <Svg size={size} className={className}>
    <circle cx="12" cy="12" r="10" />
    <polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76" />
  </Svg>
));

export const VxTimer = memo(({ size = 14, className }: IconProps) => (
  <Svg size={size} className={className}>
    <circle cx="12" cy="13" r="8" />
    <path d="M12 9v4l2 2M10 2h4M19 5l1.5 1.5" />
  </Svg>
));

export const VxBell = memo(({ size = 14, className }: IconProps) => (
  <Svg size={size} className={className}>
    <path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9" />
    <path d="M10.3 21a1.94 1.94 0 0 0 3.4 0" />
  </Svg>
));
