import { memo } from 'react';
import { useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { SyncBadge } from '../../together/SyncBadge';
import { ChevronLeftIcon, HourglassIcon } from '../../ui';
import { RoomAccessToggle } from './RoomAccessToggle';
import { RoomCodeChip } from './RoomCodeChip';
import { RoomLeaveButton } from './RoomLeaveButton';
import { RoomRules } from './RoomRules';
import { RoomSleeve } from './RoomSleeve';
import { RoomTitle } from './RoomTitle';
import { RoomTuning } from './RoomTuning';

const RoomHeaderControls = memo(function RoomHeaderControls({ onBack }: { onBack?: () => void }) {
  const t = useT();
  const isHost = useSlice('ui.chat_room_header', (h) => h?.is_host ?? false);
  const moderation = useSlice('ui.chat_room_header', (h) => h?.moderation ?? false);

  return (
    <div className="ch-rm-head__in">
      <div className="ch-rm-head__top">
        {onBack && (
          <button
            type="button"
            aria-label={t('chThreadBack')}
            data-ui="back"
            onClick={onBack}
            className="ch-rm-head__back"
          >
            <ChevronLeftIcon size={17} />
          </button>
        )}
        <div className="ch-rm-head__title">
          <RoomTitle />
        </div>
        <span
          title={t('chRmEphemeral')}
          aria-label={t('chRmEphemeral')}
          className="ch-rm-ephemeral"
        >
          <HourglassIcon size={13} />
        </span>
        <RoomAccessToggle />
      </div>

      <div className="ch-rm-head__bot">
        <RoomCodeChip />
        <div className="ch-rm-head__sync">
          <SyncBadge />
        </div>
        {isHost && moderation && <RoomRules />}
        <RoomTuning />
        <RoomLeaveButton />
      </div>
    </div>
  );
});

export const RoomHeader = memo(function RoomHeader({ onBack }: { onBack?: () => void }) {
  return (
    <ProfileScope id="chat-room-header">
      <header className="ch-rm-head">
        <RoomSleeve />
        <RoomHeaderControls onBack={onBack} />
      </header>
    </ProfileScope>
  );
});
