import { memo } from 'react';
import { useSlice } from '../../core';
import type { VoiceSource } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { HeadphonesIcon, KeyboardIcon, MicIcon } from '../../ui';
import { VxStop, VxWand } from '../icons';
import { Orb } from '../Orb';
import { Waveform } from '../Waveform';
import { CloseX, Dots } from './parts';

const PartialText = memo(function PartialText({ thinking }: { thinking: boolean }) {
  const t = useT();
  const partial = useSlice('ui.voice_heard', (h) => h?.partial ?? '');

  if (partial) {
    return <div className="vx-listen-text">{partial}</div>;
  }
  return (
    <div className="vx-listen-text is-idle">
      {thinking ? t('vxHudThinking') : t('vxHudListening')}
      <Dots />
    </div>
  );
});

function SourceBadge({ source }: { source: VoiceSource | null }) {
  return (
    <span aria-hidden="true" className="vx-listen-badge">
      {source === 'hotkey' ? (
        <KeyboardIcon size={10} />
      ) : source === 'headset' ? (
        <HeadphonesIcon size={10} />
      ) : source === 'wake' ? (
        <VxWand size={10} />
      ) : (
        <MicIcon size={10} />
      )}
    </span>
  );
}

export const ListeningView = memo(function ListeningView({
  source,
  thinking,
  input,
  onStop,
  onClose,
}: {
  source: VoiceSource | null;
  thinking: boolean;
  input: string | null;
  onStop: () => void;
  onClose: () => void;
}) {
  const t = useT();

  return (
    <>
      <div className="vx-listen-orb">
        <ProfileScope id="voice-orb">
          <Orb
            size={44}
            mode={thinking ? 'thinking' : 'listening'}
            input={input}
            label={thinking ? t('vxHudThinking') : t('vxHudListening')}
          />
        </ProfileScope>
        <SourceBadge source={source} />
      </div>

      <div className="vx-listen-col">
        <ProfileScope id="voice-heard">
          <PartialText thinking={thinking} />
        </ProfileScope>
        <div className="vx-listen-strip">
          {thinking ? (
            <div className="vx-shimmer" />
          ) : (
            <ProfileScope id="voice-waveform">
              <Waveform width={236} height={20} input={input} />
            </ProfileScope>
          )}
        </div>
      </div>

      {!thinking && (
        <button
          type="button"
          aria-label={t('vxHudStop')}
          title={t('vxHudStop')}
          onClick={onStop}
          className="vx-stop-btn"
        >
          <VxStop size={12} />
        </button>
      )}
      <CloseX onClick={onClose} label={t('vxHudCancel')} />
    </>
  );
});
