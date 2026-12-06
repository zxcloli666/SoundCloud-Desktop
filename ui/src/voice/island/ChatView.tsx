import { memo } from 'react';
import { useSlice } from '../../core';
import type { Failure, VoiceChatPhase, VoiceId } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { MessageCircleIcon, VolumeIcon } from '../../ui';
import { chatFailureKey } from '../format';
import { VxAlert, VxEar } from '../icons';
import { VoiceAvatar } from '../VoiceAvatar';
import { voiceById } from '../voices';
import { Waveform } from '../Waveform';
import { ChatMarks } from './ChatMarks';
import { CloseX } from './parts';
import { ReplyText } from './ReplyText';

export const ChatView = memo(function ChatView({
  heard,
  phase,
  voiceId,
  speaking,
  coming,
  following,
  talking,
  input,
  undoId,
  voiceLost,
  failure,
  onUndo,
  onClose,
}: {
  heard: string;
  phase: VoiceChatPhase;
  voiceId: VoiceId;
  speaking: boolean;
  coming: boolean;
  following: boolean;
  talking: boolean;
  input: string | null;
  undoId: string | null;
  voiceLost: boolean;
  failure: Failure | null;
  onUndo: () => void;
  onClose: () => void;
}) {
  const t = useT();
  const hasContent = useSlice('ui.voice_reply', (r) =>
    Boolean((r?.text.length ?? 0) > 0 || (r?.marks.length ?? 0) > 0),
  );
  const voice = voiceById(voiceId);
  const waiting = coming || (phase === 'live' && !hasContent && !speaking);
  const busy = phase === 'live' || speaking;
  const soloFailure = phase === 'failed' && !hasContent;

  return (
    <>
      <div className={phase === 'failed' ? 'vx-chat-face is-dim' : 'vx-chat-face'}>
        <VoiceAvatar voice={voice} size={40} speaking={speaking} />
        {waiting && (
          <span
            aria-hidden="true"
            className="vx-chat-spin"
            style={{
              background: `conic-gradient(from 0deg, transparent, ${voice.glow} 120deg, transparent 220deg)`,
            }}
          />
        )}
      </div>

      <div className="vx-chat-col">
        <div className="vx-chat-head">
          <span className="vx-chat-name">{t(voice.nameKey)}</span>
          {heard && <span className="vx-chat-heard">{t('vxQuote', { text: heard })}</span>}
          {talking && (
            <span data-ui="voice-talk" className="vx-talk-chip">
              <MessageCircleIcon size={10} />
              {t('vxHudTalk')}
            </span>
          )}
        </div>

        {!soloFailure && (
          <ProfileScope id="voice-reply">
            <ReplyText live={phase === 'live'} />
          </ProfileScope>
        )}

        <ChatMarks undoId={phase === 'done' ? undoId : null} onUndo={onUndo} />

        {phase === 'failed' && failure && (
          <div className={soloFailure ? 'vx-chat-fail is-solo' : 'vx-chat-fail'}>
            {!soloFailure && <VxAlert size={12} />}
            <span>{t(chatFailureKey(failure))}</span>
          </div>
        )}

        {voiceLost && (
          <div className="vx-chat-lost">
            <VolumeIcon size={11} level={0} />
            <span>{t('vxErrTtsFailed')}</span>
          </div>
        )}

        {following && (
          <div data-ui="voice-follow" className="vx-follow">
            <VxEar size={12} />
            <span>{t('vxHudListening')}</span>
            <Waveform width={150} height={14} input={input} />
          </div>
        )}
      </div>

      <CloseX onClick={onClose} label={busy ? t('vxHudHush') : t('close')} />
    </>
  );
});
