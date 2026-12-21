import { memo, type ReactNode } from 'react';
import type { ThemeCatalogItemView } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import {
  ArrowDownToLineIcon,
  ArrowUpIcon,
  CheckIcon,
  LoaderIcon,
  LockIcon,
  SafeImg,
} from '../../ui';

export function ThemeSwatch({
  accent,
  background,
  children,
}: {
  accent: string;
  background: string;
  children?: ReactNode;
}) {
  return (
    <div className="ap-theme-swatch" style={{ background }}>
      <div
        className="ap-theme-swatch__dot"
        style={{ background: accent, boxShadow: `0 0 18px ${accent}80` }}
      />
      <div className="ap-theme-swatch__bar" />
      {children}
    </div>
  );
}

function Badge({
  title,
  tone,
  children,
}: {
  title: string;
  tone?: 'accent' | 'bad';
  children: ReactNode;
}) {
  const cls =
    tone === 'accent'
      ? 'ap-theme-badge ap-theme-badge--accent'
      : tone === 'bad'
        ? 'ap-theme-badge ap-theme-badge--bad'
        : 'ap-theme-badge';
  return (
    <span title={title} data-scheme="dark" className={cls}>
      {children}
    </span>
  );
}

export const ThemeTile = memo(function ThemeTile({
  item,
  busy,
  onOpen,
}: {
  item: ThemeCatalogItemView;
  busy: boolean;
  onOpen: (id: string) => void;
}) {
  const t = useT();

  return (
    <button
      type="button"
      onClick={() => onOpen(item.id)}
      data-active={item.active ? 'true' : 'false'}
      className={item.locked ? 'set-tile ap-theme-tile is-locked' : 'set-tile ap-theme-tile'}
    >
      <div className="set-tile-art ap-theme-art">
        <SafeImg
          src={item.preview_url}
          alt=""
          loading="lazy"
          decoding="async"
          draggable={false}
          fallback={
            <ThemeSwatch
              accent={item.accent ?? '#ffffff'}
              background={item.background ?? '#0b0b0e'}
            />
          }
        />

        <div className="ap-theme-badges">
          {item.is_broken && (
            <Badge title={t('apThemesBroken')} tone="bad">
              <span className="set-dot" style={{ background: 'currentColor' }} />
            </Badge>
          )}
          {item.has_update && (
            <Badge title={t('apThemesHasUpdate')} tone="accent">
              <ArrowUpIcon size={12} />
            </Badge>
          )}
          {item.locked && (
            <Badge title={t('apThemesNeedsApp', { version: item.min_app ?? '' })}>
              <LockIcon size={12} />
            </Badge>
          )}
          {item.installed && !item.active && !item.has_update && !item.is_broken && (
            <Badge title={t('apThemesInstalled')}>
              <ArrowDownToLineIcon size={12} />
            </Badge>
          )}
          {item.active && (
            <Badge title={t('stThemesActive')} tone="accent">
              <CheckIcon size={12} />
            </Badge>
          )}
        </div>

        {busy && (
          <div className="ap-theme-busy">
            <LoaderIcon size={20} className="ap-spin" />
          </div>
        )}
      </div>

      <div className="set-tile-label">
        <div className="set-truncate">{item.name}</div>
        {item.author_name && <div className="ap-theme-author">{item.author_name}</div>}
      </div>
    </button>
  );
});
