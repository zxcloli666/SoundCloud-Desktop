import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { WaveIcon } from '../ui';

export const QueueEmpty = memo(function QueueEmpty() {
  const t = useT();
  const busy = useSlice('ui.queue_head', (h) => h?.starting_wave ?? false);

  return (
    <div data-ui="queue-empty" className="q-empty">
      <div className="q-disc" aria-hidden="true" />
      <div className="q-empty__copy">
        <p className="q-empty__title">{t('queueEmpty')}</p>
        <p className="q-empty__hint">{t('queueEmptyHint')}</p>
      </div>
      <button
        type="button"
        disabled={busy}
        onClick={() => void rpc('ui.queue_play_wave').catch(() => {})}
        className="q-empty__cta"
      >
        <WaveIcon size={15} />
        <span>{t('playWave')}</span>
      </button>
    </div>
  );
});
