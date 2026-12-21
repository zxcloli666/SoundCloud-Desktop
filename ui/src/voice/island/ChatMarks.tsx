import { memo } from 'react';
import { useSlice } from '../../core';
import type { VoiceToolMarkView } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { toolLabelKey } from '../format';
import { VxUndo } from '../icons';
import { markIcon } from '../intentIcon';

const LABELLED = 2;
const EMPTY_MARKS: VoiceToolMarkView[] = [];

function sameMarks(a: VoiceToolMarkView[], b: VoiceToolMarkView[]): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    const x = a[i]!;
    const y = b[i]!;
    if (
      x.tool !== y.tool ||
      x.raw_tool !== y.raw_tool ||
      x.ok !== y.ok ||
      x.text !== y.text ||
      x.intent !== y.intent
    ) {
      return false;
    }
  }
  return true;
}

export const ChatMarks = memo(function ChatMarks({
  undoId,
  onUndo,
}: {
  undoId: string | null;
  onUndo: () => void;
}) {
  const t = useT();
  const marks = useSlice('ui.voice_reply', (r) => r?.marks ?? EMPTY_MARKS, sameMarks);

  if (marks.length === 0 && !undoId) return null;
  const showLabels = marks.length <= LABELLED;

  return (
    <div data-ui="voice-marks" className="vx-marks">
      {marks.map((mark, i) => {
        const label = mark.text || (mark.tool ? t(toolLabelKey(mark.tool)) : mark.raw_tool);
        return (
          <span
            key={`${mark.raw_tool}-${i}`}
            role="img"
            aria-label={label}
            title={label}
            data-ok={mark.ok ? 'true' : 'false'}
            className="vx-mark"
          >
            {markIcon(mark, 11)}
            {showLabels && <span className="vx-mark__label">{label}</span>}
          </span>
        );
      })}
      {undoId && (
        <button type="button" onClick={onUndo} className="vx-mark-undo">
          <VxUndo size={10} />
          {t('vxHudUndo')}
        </button>
      )}
    </div>
  );
});
