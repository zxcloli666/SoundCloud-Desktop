import { memo } from 'react';
import type { VoiceId } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { VoiceAvatar } from '../VoiceAvatar';
import { voiceById } from '../voices';
import { CloseX } from './parts';

const BARS = [0, 1, 2, 3, 4, 5, 6];

export const SpeakingView = memo(function SpeakingView({
  voiceId,
  onClose,
}: {
  voiceId: VoiceId;
  onClose: () => void;
}) {
  const t = useT();
  const voice = voiceById(voiceId);

  return (
    <>
      <VoiceAvatar voice={voice} size={40} speaking />
      <div className="vx-text">
        <div className="vx-title is-single">{t(voice.nameKey)}</div>
        <div aria-hidden="true" className="vx-speak-bars">
          {BARS.map((i) => (
            <span
              key={i}
              className="vx-speak-bar"
              style={{
                animationDuration: `${0.7 + (i % 3) * 0.18}s`,
                animationDelay: `${i * 0.09}s`,
              }}
            />
          ))}
        </div>
      </div>
      <CloseX onClick={onClose} label={t('vxHudHush')} />
    </>
  );
});
