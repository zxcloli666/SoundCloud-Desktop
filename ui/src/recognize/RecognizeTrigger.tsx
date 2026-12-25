import { memo } from 'react';
import { useT } from '../i18n';
import { RecognizeGlyph } from './RecognizeVisualizer';
import { openRecognizeModal, useRecognizeState } from './store';
import './RecognizeTrigger.css';

export const RecognizeTrigger = memo(function RecognizeTrigger() {
  const t = useT();
  const phase = useRecognizeState((s) => s.phase);
  const listening = phase === 'listening' || phase === 'matching';

  return (
    <button
      type="button"
      className="rec-trigger"
      data-ui="recognize-trigger"
      data-state={listening ? 'listening' : 'idle'}
      aria-label={t('recTriggerTitle')}
      title={t('recTriggerTitle')}
      onMouseDown={(event) => event.preventDefault()}
      onClick={openRecognizeModal}
    >
      <RecognizeGlyph size={15} />
    </button>
  );
});
