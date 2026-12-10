import { memo, type ReactNode, useState } from 'react';
import { backdropPresetOf } from '../../assets/backdrops';
import type { BackdropPresetView, BackdropTone } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { BanIcon, CheckIcon, imageProxyUrl, LoaderIcon, StarIcon, usePerfGates } from '../../ui';
import { presetLabelKey } from './format';

export const Tile = memo(function Tile({
  label,
  ui,
  current,
  pending,
  disabled,
  starred,
  onPick,
  onFocus,
  children,
}: {
  label: string;
  ui?: string;
  current: boolean;
  pending: boolean;
  disabled?: boolean;
  starred?: boolean;
  onPick: () => void;
  onFocus: () => void;
  children: ReactNode;
}) {
  const cls = ['ch-bg-tile', current && 'is-current', disabled && 'is-disabled']
    .filter(Boolean)
    .join(' ');
  return (
    <button
      type="button"
      data-tile=""
      data-ui={ui}
      aria-label={label}
      aria-pressed={current}
      aria-busy={pending}
      aria-disabled={disabled}
      onClick={() => !disabled && onPick()}
      onFocus={onFocus}
      onMouseEnter={onFocus}
      className={cls}
    >
      {children}
      {current && !pending && (
        <span className="ch-bg-tile__check">
          <CheckIcon size={11} />
        </span>
      )}
      {starred && !current && (
        <span className="ch-bg-tile__star">
          <StarIcon size={10} filled />
        </span>
      )}
      {pending && (
        <span data-scheme="dark" className="ch-bg-tile__pending">
          <LoaderIcon size={18} className="ch-bg-spin" />
        </span>
      )}
    </button>
  );
});

export function TileLabel({ tone, children }: { tone: BackdropTone; children: ReactNode }) {
  return (
    <span data-scheme={tone === 'dark' ? 'dark' : 'white'} className="ch-bg-tile__label">
      {children}
    </span>
  );
}

export const NoneTile = memo(function NoneTile({
  coverRaw,
  current,
  pending,
  disabled,
  onPick,
  onFocus,
}: {
  coverRaw: string | null;
  current: boolean;
  pending: boolean;
  disabled: boolean;
  onPick: () => void;
  onFocus: () => void;
}) {
  const t = useT();
  const perf = usePerfGates();
  const label = t('chBgNone');
  const cover = imageProxyUrl(coverRaw, 't200x200');
  const blur = Math.round(14 * perf.blurScale);
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);

  return (
    <Tile
      label={label}
      current={current}
      pending={pending}
      disabled={disabled}
      onPick={onPick}
      onFocus={onFocus}
    >
      <span className="ch-bg-tile__none-bg" />
      {cover && blur > 0 && brokenSrc !== cover && (
        <img
          src={cover}
          alt=""
          draggable={false}
          onError={() => setBrokenSrc(cover)}
          className="ch-bg-tile__none-cover"
          style={{ filter: `blur(${blur}px) saturate(1.4)` }}
        />
      )}
      <span className="ch-bg-tile__center">
        <BanIcon size={16} />
        <span className="ch-bg-tile__text">{label}</span>
      </span>
    </Tile>
  );
});

export const PresetTile = memo(function PresetTile({
  preset,
  current,
  pending,
  disabled,
  live,
  onPick,
  onFocus,
}: {
  preset: BackdropPresetView;
  current: boolean;
  pending: boolean;
  disabled: boolean;
  live: boolean;
  onPick: () => void;
  onFocus: () => void;
}) {
  const t = useT();
  const asset = backdropPresetOf(preset.id);
  const label = t(presetLabelKey(preset.id));
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  if (!asset) return null;

  return (
    <Tile
      label={label}
      current={current}
      pending={pending}
      disabled={disabled}
      onPick={onPick}
      onFocus={onFocus}
    >
      {brokenSrc !== asset.tile && (
        <img
          src={asset.tile}
          alt=""
          draggable={false}
          decoding="async"
          onError={() => setBrokenSrc(asset.tile)}
          className={live ? 'ch-bg-tile__preset is-live' : 'ch-bg-tile__preset'}
        />
      )}
      {live && (
        <span
          aria-hidden="true"
          className={
            preset.tone === 'dark' ? 'ch-bg-tile__sheen is-dark' : 'ch-bg-tile__sheen is-light'
          }
        />
      )}
      <TileLabel tone={preset.tone}>{label}</TileLabel>
    </Tile>
  );
});
