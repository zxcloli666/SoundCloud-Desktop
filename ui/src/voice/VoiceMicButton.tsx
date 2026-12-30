import { memo, useCallback, useRef } from 'react';
import { rpc, useMobileUi, useSlice } from '../core';
import type { VoiceMicUiView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { MicIcon } from '../ui';
import { useLevelDrive } from './level';
import './voice.css';

const IDLE_MIC: VoiceMicUiView = {
  visible: false,
  listening: false,
  busy: false,
  phase: 'idle',
};

function selectMic(m: VoiceMicUiView | undefined): VoiceMicUiView {
  return m ?? IDLE_MIC;
}

function sameMic(a: VoiceMicUiView, b: VoiceMicUiView): boolean {
  return a.visible === b.visible && a.listening === b.listening && a.busy === b.busy;
}

export const VoiceMicButton = memo(function VoiceMicButton() {
  const t = useT();
  const mobile = useMobileUi();
  const { visible, listening, busy } = useSlice('ui.voice_mic', selectMic, sameMic);
  const btnRef = useRef<HTMLButtonElement>(null);
  useLevelDrive(btnRef, null, listening);

  const onClick = useCallback(() => {
    void rpc('ui.voice_toggle_mic', { source: 'button' }).catch(() => {});
  }, []);

  if (mobile || !visible) return null;

  const active = listening || busy;
  const label = listening ? t('vxHudStop') : t('vxMicTalk');

  return (
    <button
      ref={btnRef}
      type="button"
      data-ui="voice-mic"
      data-state={listening ? 'listening' : busy ? 'thinking' : 'idle'}
      title={label}
      aria-label={label}
      aria-pressed={listening}
      className={active ? 'npb-btn vx-mic is-active' : 'npb-btn vx-mic'}
      onClick={onClick}
    >
      {listening && <span aria-hidden="true" className="vx-mic__pulse" />}
      {busy && <span aria-hidden="true" className="vx-mic__spin" />}
      <span className="vx-mic__icon">
        <MicIcon size={16} />
      </span>
    </button>
  );
});
