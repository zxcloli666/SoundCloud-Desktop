import { memo } from 'react';
import { backdropPresetOf } from '../../assets/backdrops';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import {
  ChevronRightIcon,
  EyeOffIcon,
  HourglassIcon,
  ImageIcon,
  LockIcon,
  StarIcon,
} from '../../ui';

export const BackdropRow = memo(function BackdropRow({ convId }: { convId: string }) {
  const t = useT();
  const row = useSlice(`ui_chat_backdrop:${convId}`, (b) => b?.infoRow);
  if (!row?.visible) return null;

  const preset = backdropPresetOf(row.presetId);
  const closed = row.access === 'role' || row.access === 'pending';

  return (
    <button
      type="button"
      data-ui="chat-info-backdrop"
      data-access={row.access}
      aria-busy={row.access === 'loading'}
      onClick={() =>
        void rpc('ui.chat_backdrop_open', { kind: 'picker', scope: convId }).catch(() => {})
      }
      className="ch-bg-info-row"
    >
      <span className="ch-bg-info-row__ico">
        <ImageIcon size={14} />
      </span>
      <span className={closed ? 'ch-bg-info-row__label is-closed' : 'ch-bg-info-row__label'}>
        {t('chBgTitle')}
      </span>
      {row.hasBackdrop && (
        <span className="ch-bg-info-row__swatch">
          {preset && (
            <img
              src={preset.tile}
              alt=""
              draggable={false}
              className={row.hidden ? 'ch-bg-info-row__img is-hidden' : 'ch-bg-info-row__img'}
            />
          )}
          {(row.hidden || !preset) && (
            <span className="ch-bg-info-row__swatch-ico">
              {row.hidden ? <EyeOffIcon size={11} /> : <ImageIcon size={11} />}
            </span>
          )}
        </span>
      )}
      {row.access === 'role' && (
        <span className="ch-bg-info-row__mark">
          <LockIcon size={13} />
        </span>
      )}
      {row.access === 'pending' && (
        <span className="ch-bg-info-row__mark">
          <HourglassIcon size={13} />
        </span>
      )}
      {row.access === 'star' && (
        <span className="ch-bg-accent">
          <StarIcon size={12} filled />
        </span>
      )}
      {!closed && (
        <span className="ch-bg-info-row__chev">
          <ChevronRightIcon size={14} />
        </span>
      )}
    </button>
  );
});
