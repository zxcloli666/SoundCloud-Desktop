import { memo } from 'react';
import type { VoiceIslandEntity } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { MicIcon } from '../../ui';
import { kindIcon } from '../intentIcon';
import { CloseX, KeyCap } from './parts';

function ChoiceCard({
  entity,
  index,
  onPick,
}: {
  entity: VoiceIslandEntity;
  index: 1 | 2;
  onPick: () => void;
}) {
  return (
    <button type="button" onClick={onPick} className="vx-ask__card">
      <span className="vx-ask__icon">{kindIcon(entity.kind, 14)}</span>
      <span className="vx-ask__meta">
        <div className="vx-ask__name">{entity.name}</div>
        {entity.kind !== 'artist' && entity.artist && (
          <div className="vx-ask__artist">{entity.artist}</div>
        )}
      </span>
      <KeyCap>{index}</KeyCap>
    </button>
  );
}

export const AskView = memo(function AskView({
  heard,
  first,
  second,
  onPick,
  onClose,
}: {
  heard: string;
  first: VoiceIslandEntity;
  second: VoiceIslandEntity | null;
  onPick: (choice: 'first' | 'second') => void;
  onClose: () => void;
}) {
  const t = useT();

  return (
    <div className="vx-ask">
      <div className="vx-ask__head">
        <span className="vx-ask__mic" title={t('vxHudAnswerByVoice')}>
          <MicIcon size={13} />
          <span aria-hidden="true" className="vx-ask__dot" />
        </span>
        <div className="vx-ask__title">
          {second ? t('vxHudAsk') : t('vxHudAskOne')}
          {heard && <span className="vx-ask__heard"> · {t('vxQuote', { text: heard })}</span>}
        </div>
        <CloseX onClick={onClose} label={t('vxHudCancel')} />
      </div>
      <div className="vx-ask__row">
        <ChoiceCard entity={first} index={1} onPick={() => onPick('first')} />
        {second && <ChoiceCard entity={second} index={2} onPick={() => onPick('second')} />}
      </div>
    </div>
  );
});
