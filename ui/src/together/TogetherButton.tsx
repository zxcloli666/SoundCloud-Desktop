import { memo } from 'react';
import { useOpenRoomChat } from '../chat/openChat';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { UsersIcon } from '../ui';
import './together.css';

export const TogetherButton = memo(function TogetherButton() {
  const t = useT();
  const openRoomChat = useOpenRoomChat();
  const open = useSlice('ui.together_shell', (s) => s?.open ?? false);
  const inRoom = useSlice('ui.together_shell', (s) => s?.in_room ?? false);
  const reconnecting = useSlice('ui.together_shell', (s) => s?.reconnecting ?? false);
  const onlineCount = useSlice('ui.together_shell', (s) => s?.online_count ?? 0);
  const docked = useSlice('ui.together_shell', (s) => s?.docked ?? false);

  const onClick = () => {
    if (inRoom && docked) {
      openRoomChat();
      return;
    }
    void rpc('ui.together_toggle').catch(() => {});
  };

  return (
    <button
      type="button"
      data-ui="player-together"
      data-state={open ? 'open' : 'closed'}
      data-live={inRoom ? 'true' : undefined}
      aria-expanded={open}
      aria-label={t('tgTitle')}
      title={t('tgTitle')}
      className={inRoom || open ? 'npb-btn tg-trigger is-active' : 'npb-btn tg-trigger'}
      onClick={onClick}
    >
      <UsersIcon size={16} />
      {inRoom && (
        <span className={reconnecting ? 'tg-trigger__badge is-warn' : 'tg-trigger__badge'}>
          {onlineCount}
        </span>
      )}
    </button>
  );
});
