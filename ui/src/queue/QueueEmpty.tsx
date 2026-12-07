import { memo, useState } from 'react';
import { rpc } from '../core';
import { useT } from '../i18n';
import { WaveIcon } from '../ui';

export const QueueEmpty = memo(function QueueEmpty() {
  const t = useT();
  const [busy, setBusy] = useState(false);

  const onPlayWave = async () => {
    if (busy) return;
    setBusy(true);
    try {
      await rpc('library.play_station', { station: 'wave' });
    } catch {
    } finally {
      setBusy(false);
    }
  };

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
        onClick={() => void onPlayWave()}
        className="q-empty__cta"
      >
        <WaveIcon size={15} />
        <span>{t('playWave')}</span>
      </button>
    </div>
  );
});
