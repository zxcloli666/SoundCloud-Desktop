import { memo, type ReactNode, useState } from 'react';
import type { SliderRange } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CloseIcon, ImageIcon, LoaderIcon, MonitorIcon, MonitorOffIcon, SafeImg } from '../../ui';
import { SettingsChip, SettingsRange, SettingsRow } from '../primitives';

export const WallThumb = memo(function WallThumb({
  url,
  pressed,
  dim,
  badge,
  onClick,
  onRemove,
}: {
  url: string;
  pressed: boolean;
  dim: boolean;
  badge: ReactNode;
  onClick: () => void;
  onRemove: () => void;
}) {
  const t = useT();
  return (
    <div className={dim ? 'ap-wp-tile-wrap is-dim' : 'ap-wp-tile-wrap'}>
      <button type="button" aria-pressed={pressed} onClick={onClick} className="set-thumb">
        <SafeImg
          src={url}
          alt=""
          decoding="async"
          loading="lazy"
          fallback={<ImageIcon size={15} />}
        />
      </button>
      {badge && <span className="ap-wp-badge">{badge}</span>}
      <button
        type="button"
        aria-label={t('apWpRemove')}
        title={t('apWpRemove')}
        className="ap-wp-remove"
        onClick={onRemove}
      >
        <CloseIcon size={10} />
      </button>
    </div>
  );
});

export const AddThumb = memo(function AddThumb({
  icon,
  label,
  pressed,
  disabled,
  onClick,
}: {
  icon: ReactNode;
  label: string;
  pressed?: boolean;
  disabled?: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      data-dashed=""
      aria-pressed={pressed}
      disabled={disabled}
      onClick={onClick}
      className="set-thumb"
    >
      {icon}
      <span>{label}</span>
    </button>
  );
});

export const DesktopThumb = memo(function DesktopThumb({
  following,
  available,
  probing,
  lost,
  url,
  onClick,
}: {
  following: boolean;
  available: boolean;
  probing: boolean;
  lost: boolean;
  url: string | null;
  onClick: () => void;
}) {
  const t = useT();
  const [brokenUrl, setBrokenUrl] = useState<string | null>(null);
  const missing = following ? lost || (url !== null && brokenUrl === url) : !probing && !available;
  const preview = following && !missing ? url : null;

  return (
    <button
      type="button"
      aria-pressed={following}
      disabled={!following && (missing || probing)}
      title={t(missing ? 'apWpDesktopMissing' : 'stWallpaperDesktop')}
      onClick={onClick}
      className="set-thumb"
    >
      {preview ? (
        <>
          <SafeImg src={preview} alt="" decoding="async" onError={() => setBrokenUrl(preview)} />
          <span className="ap-wp-desk-tag">
            <MonitorIcon size={11} />
            <span>{t('stWallpaperDesktop')}</span>
          </span>
        </>
      ) : (
        <>
          {probing ? (
            <LoaderIcon size={15} className="ap-spin" />
          ) : missing ? (
            <MonitorOffIcon size={15} />
          ) : (
            <MonitorIcon size={15} />
          )}
          <span>{t('stWallpaperDesktop')}</span>
        </>
      )}
    </button>
  );
});

export function WallSlider({
  title,
  value,
  range,
  label,
  onChange,
}: {
  title: string;
  value: number;
  range: SliderRange;
  label: string;
  onChange: (next: number) => void;
}) {
  return (
    <SettingsRow title={title} value={<SettingsChip>{label}</SettingsChip>} stacked>
      <SettingsRange
        value={value}
        min={range.min}
        max={range.max}
        step={range.step}
        ariaLabel={title}
        onChange={onChange}
      />
    </SettingsRow>
  );
}
