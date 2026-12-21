import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { ImageIcon, TriangleAlertIcon } from '../../ui';

export const UploadChip = memo(function UploadChip({
  convId,
  scope = null,
}: {
  convId: string | null;
  scope?: string | null;
}) {
  const t = useT();
  const key: `ui_chat_backdrop:${string}` = convId
    ? `ui_chat_backdrop:${convId}`
    : 'ui_chat_backdrop:';
  const chip = useSlice(key, (b) => (convId ? (b?.upload_chip ?? null) : null));
  if (!chip) return null;

  return (
    <div className="ch-bg-chip-wrap">
      <button
        type="button"
        onClick={() => void rpc('ui.chat_backdrop_open', { kind: 'picker', scope }).catch(() => {})}
        className={chip.failed ? 'ch-bg-chip is-failed' : 'ch-bg-chip'}
      >
        {!chip.failed && (
          <span
            aria-hidden="true"
            className="ch-bg-chip__fill"
            style={{ width: `${chip.percent}%` }}
          />
        )}
        <span className="ch-bg-chip__inner">
          {chip.failed ? (
            <TriangleAlertIcon size={12} />
          ) : (
            <ImageIcon size={12} className="ch-bg-accent" />
          )}
          <span className="ch-bg-chip__text">
            {chip.failed ? t('chBgChipFailed') : t('chBgChip', { percent: chip.percent })}
          </span>
        </span>
      </button>
    </div>
  );
});
