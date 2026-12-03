import { useEffect, useRef, useState } from 'react';
import { rpc } from '../core';
import type { LibraryArrangeMode } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  ArrowDownAzIcon,
  ArrowUpDownIcon,
  CheckIcon,
  ClockIcon,
  LinkIcon,
  Menu,
  MenuItem,
  UserIcon,
} from '../ui';

const ARRANGE_ITEMS: ReadonlyArray<{ mode: LibraryArrangeMode; key: MessageKey }> = [
  { mode: 'reverse', key: 'plArrangeReverse' },
  { mode: 'title', key: 'plArrangeTitle' },
  { mode: 'artist', key: 'plArrangeArtist' },
  { mode: 'duration', key: 'plArrangeDuration' },
];

function arrangeIcon(mode: LibraryArrangeMode) {
  switch (mode) {
    case 'reverse':
      return <ArrowUpDownIcon size={14} />;
    case 'title':
      return <ArrowDownAzIcon size={14} />;
    case 'artist':
      return <UserIcon size={14} />;
    case 'duration':
      return <ClockIcon size={14} />;
  }
}

export function CopyLinkBtn({ url }: { url: string | null }) {
  const t = useT();
  const [copied, setCopied] = useState(false);
  const timer = useRef<number | null>(null);
  useEffect(
    () => () => {
      if (timer.current !== null) window.clearTimeout(timer.current);
    },
    [],
  );
  if (!url) return null;

  const copy = () => {
    let clean = url;
    try {
      const parsed = new URL(url);
      for (const p of ['utm_medium', 'utm_campaign', 'utm_source']) parsed.searchParams.delete(p);
      clean = parsed.toString().replace(/\?$/, '');
    } catch {
      clean = url;
    }
    void navigator.clipboard?.writeText(clean).catch(() => {});
    setCopied(true);
    if (timer.current !== null) window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setCopied(false), 1600);
  };

  return (
    <button
      type="button"
      onClick={copy}
      title={copied ? t('copied') : t('copyLink')}
      aria-label={copied ? t('copied') : t('copyLink')}
      className={copied ? 'pl-rail__btn is-ok' : 'pl-rail__btn'}
    >
      {copied ? <CheckIcon size={16} /> : <LinkIcon size={16} />}
    </button>
  );
}

export function ArrangeBtn({ disabled }: { disabled: boolean }) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLButtonElement | null>(null);
  const label = disabled ? t('plArrangeWait') : t('plArrange');

  return (
    <>
      <button
        ref={ref}
        type="button"
        disabled={disabled}
        title={label}
        aria-label={label}
        onClick={() => setOpen((v) => !v)}
        className={open ? 'pl-rail__btn is-open' : 'pl-rail__btn'}
      >
        <ArrowUpDownIcon size={16} />
      </button>
      <Menu
        open={open}
        anchorRef={ref}
        align="end"
        width={220}
        ariaLabel={t('plArrange')}
        onClose={() => setOpen(false)}
      >
        <div className="pl-menu-head">{t('plArrange')}</div>
        {ARRANGE_ITEMS.map(({ mode, key }) => (
          <MenuItem
            key={mode}
            icon={arrangeIcon(mode)}
            label={t(key)}
            onClick={() => {
              setOpen(false);
              void rpc('ui.playlist_arrange', { mode }).catch(() => {});
            }}
          />
        ))}
      </Menu>
    </>
  );
}
