import { memo } from 'react';
import { rpc } from '../core';
import { useLang, useT } from '../i18n';
import { MinusIcon, PlusIcon, RotateCcwIcon } from '../ui';
import { formatLyricsOffset } from './marks';
import './LyricsOffsetControl.css';

export const LyricsOffsetControl = memo(function LyricsOffsetControl({
  urn,
  offset,
}: {
  urn: string;
  offset: number;
}) {
  const t = useT();
  const lang = useLang();
  const nonZero = Math.abs(offset) >= 0.05;
  const label = formatLyricsOffset(nonZero ? offset : 0, lang);

  return (
    <div data-ui="lyrics-offset" className="ly-offset">
      <button
        type="button"
        className="ly-offset__step"
        aria-label={t('lyEarlier')}
        title={`${t('lyEarlier')} (,)`}
        onClick={() => void rpc('lyrics.step_offset', { urn, direction: -1 }).catch(() => {})}
      >
        <MinusIcon size={13} />
      </button>
      {nonZero ? (
        <button
          type="button"
          className="ly-offset__reset"
          aria-label={t('trLyricsOffsetReset')}
          title={t('trLyricsOffsetReset')}
          onClick={() => void rpc('lyrics.set_offset', { urn, seconds: 0 }).catch(() => {})}
        >
          <span className="ly-offset__val">{label}</span>
          <span className="ly-offset__icon" aria-hidden="true">
            <RotateCcwIcon size={12} />
          </span>
        </button>
      ) : (
        <span className="ly-offset__zero">{label}</span>
      )}
      <button
        type="button"
        className="ly-offset__step"
        aria-label={t('lyLater')}
        title={`${t('lyLater')} (.)`}
        onClick={() => void rpc('lyrics.step_offset', { urn, direction: 1 }).catch(() => {})}
      >
        <PlusIcon size={13} />
      </button>
    </div>
  );
});
