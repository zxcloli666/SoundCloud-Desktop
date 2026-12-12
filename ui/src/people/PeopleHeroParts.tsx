import { type CSSProperties, memo, useCallback, useState } from 'react';
import type { AuraPalette } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  CheckIcon,
  CopyIcon,
  formatCount,
  imageProxyUrl,
  SafeImg,
  StarIcon,
  UsersIcon,
} from '../ui';
import './PeopleActions.css';
import './PeopleHeroParts.css';

export function starTitleStyle(aura: AuraPalette | null | undefined): CSSProperties | undefined {
  if (!aura) return undefined;
  return {
    backgroundImage: `linear-gradient(120deg, ${aura.orbs[0]}, ${aura.orbs[1]}, ${aura.orbs[2]})`,
    backgroundSize: '200% auto',
    WebkitBackgroundClip: 'text',
    WebkitTextFillColor: 'transparent',
    backgroundClip: 'text',
  };
}

export const AvatarArtifact = memo(function AvatarArtifact({
  name,
  avatarRaw,
  hasStar,
  tier = 0,
  aura,
}: {
  name: string;
  avatarRaw: string | null | undefined;
  hasStar: boolean;
  tier?: number;
  aura: AuraPalette | null | undefined;
}) {
  const src = imageProxyUrl(avatarRaw, 't500x500');
  const ringBg = aura
    ? `conic-gradient(from 0deg, ${aura.orbs[0]}, ${aura.orbs[1]}, ${aura.orbs[2]}, ${aura.orbs[0]})`
    : undefined;

  return (
    <div data-ui="avatar" className="pp-avatar-wrap">
      {hasStar && ringBg && (
        <div className="pp-avatar-ring" aria-hidden="true">
          <div className="pp-avatar-ring__spin" style={{ background: ringBg }} />
        </div>
      )}
      <div className="pp-avatar-box">
        <SafeImg
          src={src}
          alt={name}
          decoding="async"
          draggable={false}
          fallback={
            <span className="pp-avatar-fallback" aria-hidden="true">
              <UsersIcon size={54} />
            </span>
          }
        />
        {hasStar && (
          <span className="pp-star-badge" data-tier={tier}>
            <StarIcon size={10} filled />
            <span>STAR</span>
          </span>
        )}
      </div>
    </div>
  );
});

export const VerifiedBadge = memo(function VerifiedBadge({ title }: { title: string }) {
  return (
    <span className="pp-verified" title={title} aria-label={title}>
      <CheckIcon size={13} />
    </span>
  );
});

export const ProChip = memo(function ProChip({ plan }: { plan: string }) {
  return (
    <span className="pp-pro-chip">
      <span className="pp-pro-chip__dot" aria-hidden="true" />
      <span>{plan}</span>
    </span>
  );
});

export const StatOrb = memo(function StatOrb({
  value,
  label,
}: {
  value: number | null | undefined;
  label: string;
}) {
  return (
    <div className="pp-stat-orb">
      <span className="pp-stat-orb__val">{value != null ? formatCount(value) : '—'}</span>
      <span className="pp-stat-orb__lbl">{label}</span>
    </div>
  );
});

export const CopyLinkButton = memo(function CopyLinkButton({
  url,
}: {
  url: string | null | undefined;
}) {
  const t = useT();
  const [copied, setCopied] = useState(false);

  const onCopy = useCallback(() => {
    if (!url) return;
    void navigator.clipboard?.writeText(url).catch(() => {});
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1800);
  }, [url]);

  if (!url) return null;

  return (
    <button
      type="button"
      onClick={onCopy}
      title={copied ? t('copied') : t('copyLink')}
      aria-label={copied ? t('copied') : t('copyLink')}
      className="pp-act-icon"
    >
      {copied ? <CheckIcon size={15} /> : <CopyIcon size={15} />}
    </button>
  );
});
