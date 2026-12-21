import { memo, useCallback, useEffect } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatAttachGate } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { ImagePlusIcon, LockIcon } from '../../ui';

export const AttachButton = memo(function AttachButton({
  convId,
  gate,
  full,
  roomHost,
  disabled,
}: {
  convId: string;
  gate: ChatAttachGate | null;
  full: boolean;
  roomHost: boolean;
  disabled: boolean;
}) {
  const t = useT();
  const mediaEnabled = useSlice('ui.chat_shell', (s) => s?.media_enabled ?? false);

  const onClick = useCallback(() => {
    if (disabled) return;
    if (gate && gate !== 'open') {
      void rpc('ui.chat_gate_open', { conv: convId, gate, room_host: roomHost }).catch(() => {});
      return;
    }
    if (full) return;
    void rpc('ui.chat_attach_pick', { conv: convId }).catch(() => {});
  }, [convId, gate, full, roomHost, disabled]);

  useEffect(() => {
    if (!mediaEnabled || !gate || gate === 'hidden') return;
    const onKey = (e: KeyboardEvent) => {
      if (!(e.metaKey || e.ctrlKey) || e.altKey || e.shiftKey) return;
      if (e.key.toLowerCase() !== 'u') return;
      e.preventDefault();
      onClick();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [mediaEnabled, gate, onClick]);

  if (!mediaEnabled || !gate || gate === 'hidden') return null;

  const locked = gate !== null && gate !== 'open';
  const label = full ? t('chMedCompFull') : t('chMedAttachTitle');

  return (
    <button
      type="button"
      data-ui="chat-attach"
      data-locked={locked ? '' : undefined}
      title={label}
      aria-label={label}
      disabled={disabled || (!locked && full)}
      onClick={onClick}
      className={locked ? 'ch-icon-round ch-attach-btn is-locked' : 'ch-icon-round ch-attach-btn'}
    >
      <ImagePlusIcon size={16} />
      {locked && (
        <span aria-hidden="true" className="ch-attach-btn__lock">
          <LockIcon size={9} />
        </span>
      )}
    </button>
  );
});
