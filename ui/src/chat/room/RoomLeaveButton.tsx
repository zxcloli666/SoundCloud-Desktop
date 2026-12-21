import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { PowerIcon } from '../../ui';

const ARMED_MS = 3000;

export const RoomLeaveButton = memo(function RoomLeaveButton() {
  const t = useT();
  const ends = useSlice('ui.chat_room_header', (h) => h?.ends_on_leave ?? false);
  const nextHostName = useSlice('ui.chat_room_header', (h) => h?.next_host_name ?? null);
  const [armed, setArmed] = useState(false);

  useEffect(() => {
    if (!armed) return;
    const timer = window.setTimeout(() => setArmed(false), ARMED_MS);
    return () => window.clearTimeout(timer);
  }, [armed]);

  const label = t(ends ? 'chRmEnd' : 'chRmLeave');
  const hint = nextHostName ? t('chRmLeaveHint', { name: nextHostName }) : label;

  return (
    <button
      type="button"
      title={hint}
      aria-label={hint}
      onClick={() => {
        if (armed) {
          setArmed(false);
          void rpc('rooms.leave').catch(() => {});
        } else {
          setArmed(true);
        }
      }}
      className={armed ? 'ch-rm-leave is-armed' : 'ch-rm-leave'}
    >
      <PowerIcon size={13} />
      {armed && (
        <span className="ch-rm-leave__txt">{t(ends ? 'chRmConfirmEnd' : 'chRmConfirmLeave')}</span>
      )}
    </button>
  );
});
