import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { GlobeIcon, LoaderIcon, LockIcon } from '../../ui';

export const RoomAccessToggle = memo(function RoomAccessToggle() {
  const t = useT();
  const open = useSlice('ui.chat_room_header', (h) => h?.public ?? null);
  const host = useSlice('ui.chat_room_header', (h) => h?.is_host ?? false);
  const busy = useSlice('ui.chat_room_header', (h) => h?.public_busy ?? false);

  if (open === null) return null;

  const state = t(open ? 'chRmAccessPublic' : 'chRmAccessPrivate');
  const action = t(open ? 'chRmAccessToPrivate' : 'chRmAccessToPublic');
  const cls = open ? 'ch-rm-access is-open' : 'ch-rm-access';

  if (!host) {
    return (
      <span title={state} aria-label={state} className={cls}>
        {open ? <GlobeIcon size={13} /> : <LockIcon size={13} />}
      </span>
    );
  }

  return (
    <button
      type="button"
      role="switch"
      aria-checked={open}
      title={`${state}. ${action}`}
      aria-label={action}
      disabled={busy}
      onClick={() => void rpc('ui.chat_room_set_public', { public: !open }).catch(() => {})}
      className={`${cls} is-interactive`}
    >
      {busy ? (
        <LoaderIcon size={13} className="ch-bg-spin" />
      ) : open ? (
        <GlobeIcon size={13} />
      ) : (
        <LockIcon size={13} />
      )}
    </button>
  );
});
