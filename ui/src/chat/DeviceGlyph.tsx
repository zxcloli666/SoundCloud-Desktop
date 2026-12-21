import { memo, type ReactNode } from 'react';
import type { ChatTier, Device } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { ClockIcon, LaptopIcon, MonitorIcon, SmartphoneIcon } from '../ui';

const DAYS = [0, 1, 2] as const;

export type RingTone = 'wait' | 'open' | 'closed';

export function platformIcon(platform: string, size = 16): ReactNode {
  const lower = platform.toLowerCase();
  if (lower.includes('ios') || lower.includes('android') || lower.includes('mobile')) {
    return <SmartphoneIcon size={size} />;
  }
  if (lower.includes('mac')) {
    return <LaptopIcon size={size} />;
  }
  return <MonitorIcon size={size} />;
}

export const HistoryRing = memo(function HistoryRing({
  size,
  progress,
  tone,
  stroke = 2,
  title,
  children,
}: {
  size: number;
  progress: number;
  tone: RingTone;
  stroke?: number;
  title?: string;
  children?: ReactNode;
}) {
  const radius = (size - stroke) / 2;
  const length = 2 * Math.PI * radius;
  const day = length / 3;
  const gap = Math.min(day * 0.18, stroke * 2.2);
  const span = day - gap;
  const filled = tone === 'wait' ? Math.min(1, Math.max(0, progress)) * 3 : 3;
  const center = size / 2;

  return (
    <span className="ch-ring" style={{ width: size, height: size }} title={title}>
      <svg
        width={size}
        height={size}
        viewBox={`0 0 ${size} ${size}`}
        className={`ch-ring__svg ch-ring--${tone}`}
        aria-hidden="true"
      >
        {DAYS.map((index) => {
          const share = Math.min(1, Math.max(0, filled - index));
          const offset = -(index * day + gap / 2);
          return (
            <g key={index}>
              <circle
                cx={center}
                cy={center}
                r={radius}
                fill="none"
                stroke="rgb(var(--ink) / 0.12)"
                strokeWidth={stroke}
                strokeLinecap="round"
                strokeDasharray={`${span} ${length}`}
                strokeDashoffset={offset}
              />
              <circle
                cx={center}
                cy={center}
                r={radius}
                fill="none"
                stroke="currentColor"
                strokeWidth={stroke}
                strokeLinecap="round"
                strokeDasharray={`${span * share} ${length}`}
                strokeDashoffset={offset}
                opacity={share > 0 ? 1 : 0}
              />
            </g>
          );
        })}
      </svg>
      {children}
    </span>
  );
});

export const RouteMark = memo(function RouteMark({ tier }: { tier: ChatTier }) {
  const hop = tier !== 'direct';
  return (
    <svg width="22" height="10" viewBox="0 0 22 10" style={{ flexShrink: 0 }} aria-hidden="true">
      <g stroke="currentColor" strokeOpacity={0.55} strokeWidth="1.2">
        {hop ? (
          <>
            <line x1="3" y1="5" x2="7" y2="5" />
            <line x1="15" y1="5" x2="19" y2="5" />
          </>
        ) : (
          <line x1="3" y1="5" x2="19" y2="5" />
        )}
      </g>
      <circle cx="3" cy="5" r="2" fill="currentColor" />
      <circle cx="19" cy="5" r="2" fill="currentColor" />
      {hop && (
        <path
          d="M11 1.6 L14.4 5 L11 8.4 L7.6 5 Z"
          fill={tier === 'pro' ? 'var(--color-accent)' : 'none'}
          stroke={tier === 'pro' ? 'none' : 'currentColor'}
          strokeWidth="1.2"
          strokeLinejoin="round"
        />
      )}
    </svg>
  );
});

const TIER_KEY: Record<ChatTier, MessageKey> = {
  direct: 'chDevTierDirect',
  relay: 'chDevTierRelay',
  pro: 'chDevTierPro',
};

export const DeviceFacts = memo(function DeviceFacts({
  device,
  time,
  centered = false,
}: {
  device: Device;
  time: string;
  centered?: boolean;
}) {
  const t = useT();
  return (
    <div className={centered ? 'ch-dev-facts ch-dev-facts--center' : 'ch-dev-facts'}>
      <span className="ch-dev-facts__item">
        <RouteMark tier={device.tier} />
        {t(TIER_KEY[device.tier])}
      </span>
      <span className="ch-dev-facts__item">
        <ClockIcon size={11} />
        {time}
      </span>
      <span style={{ fontVariantNumeric: 'tabular-nums' }}>
        {t('chDevVersion', { version: device.app_version })}
      </span>
    </div>
  );
});

export const DeviceGlyph = memo(function DeviceGlyph({
  device,
  waiting,
  progress,
  size,
  stroke = 2,
  outcome = null,
  title,
}: {
  device: Device;
  waiting: boolean;
  progress: number;
  size: number;
  stroke?: number;
  outcome?: 'open' | 'closed' | null;
  title?: string;
}) {
  const tone: RingTone | null = outcome ?? (waiting ? 'wait' : null);
  const tile = Math.round(size - stroke * 2 - Math.max(4, size * 0.08) * 2);

  const tileBg =
    outcome === 'closed' || device.status === 'revoked'
      ? 'rgb(var(--bad) / 0.12)'
      : outcome === 'open'
        ? 'rgb(var(--ok) / 0.14)'
        : device.current
          ? 'var(--color-accent-glow)'
          : 'rgb(var(--ink) / 0.06)';

  const tileColor =
    outcome === 'closed' || device.status === 'revoked'
      ? 'rgb(var(--bad))'
      : outcome === 'open'
        ? 'rgb(var(--ok))'
        : device.current
          ? 'var(--color-accent)'
          : 'rgb(var(--ink) / 0.65)';

  const tileNode = (
    <span
      style={{
        display: 'flex',
        width: tile,
        height: tile,
        alignItems: 'center',
        justifyContent: 'center',
        borderRadius: 999,
        background: tileBg,
        color: tileColor,
      }}
    >
      {platformIcon(device.platform, Math.round(tile * 0.5))}
    </span>
  );

  if (!tone) {
    return (
      <span className="ch-ring" style={{ width: size, height: size }} title={title}>
        {tileNode}
      </span>
    );
  }

  return (
    <HistoryRing size={size} stroke={stroke} tone={tone} progress={progress} title={title}>
      {tileNode}
    </HistoryRing>
  );
});
