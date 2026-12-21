import { memo } from 'react';
import { usePageVisible, useSlice } from '../core';
import { useT } from '../i18n';
import { RadioIcon } from '../ui';
import { unreadLabel } from './format';

export const RoomRow = memo(function RoomRow({
  selected,
  onOpen,
}: {
  selected: boolean;
  onOpen: () => void;
}) {
  const t = useT();
  const visible = usePageVisible();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const code = useSlice('ui.chat_shell', (s) => s?.room_code ?? null);
  const title = useSlice('ui.chat_shell', (s) => s?.room_title ?? null);
  const unread = useSlice('ui.chat_shell', (s) => s?.room_unread ?? 0);
  if (!code) return null;

  const label = title?.trim() || t('chRoom');
  const pulse = visible && perf === 'beauty';

  return (
    <button
      type="button"
      data-ui="chat-row"
      data-kind="room"
      aria-current={selected ? 'true' : undefined}
      onClick={onOpen}
      className="ch-row ch-row--pinned ch-row--room"
      style={{ width: 'calc(100% - 16px)', textAlign: 'left' }}
    >
      <span className="ch-av-tile ch-av-tile--accent" style={{ width: 36, height: 36 }}>
        {pulse && <span aria-hidden="true" className="ch-puck__pulse" />}
        <RadioIcon size={16} />
      </span>
      <span className="ch-row__body">
        <span className="ch-row__title" style={{ display: 'block' }}>
          {label}
        </span>
        <span
          style={{
            display: 'block',
            fontFamily: 'var(--font-mono)',
            fontSize: 11,
            letterSpacing: '0.06em',
            color: 'rgb(var(--ink) / 0.42)',
          }}
        >
          {code}
        </span>
      </span>
      {unread > 0 && <span className="ch-pill">{unreadLabel(unread)}</span>}
    </button>
  );
});
