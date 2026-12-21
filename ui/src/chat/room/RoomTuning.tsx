import { memo, useMemo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { RoomCrossfade } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { Segmented, type SegmentedOption, SlidersIcon } from '../../ui';
import { BackdropEntry } from './BackdropEntry';
import { RoomCapacity } from './RoomCapacity';
import { RoomPopover } from './RoomPopover';

const RoomTuningBody = memo(function RoomTuningBody() {
  const t = useT();
  const rules = useSlice('ui.chat_room_rules', (r) => r);

  const crossfadeOptions = useMemo<ReadonlyArray<SegmentedOption<RoomCrossfade>>>(
    () => [
      { value: 'mine', label: t('tgCrossfadeMine') },
      { value: 'room', label: t('tgCrossfadeRoom') },
    ],
    [t],
  );

  if (!rules) return null;

  return (
    <div className="ch-rm-tuning-panel">
      {!rules.is_host && (
        <div className="ch-rm-tuning__cf">
          <p className="ch-rm-tuning__lbl">{t('tgCrossfade')}</p>
          <Segmented
            ariaLabel={t('tgCrossfade')}
            options={crossfadeOptions}
            value={rules.crossfade}
            onChange={(mode) => void rpc('rooms.set_crossfade', { mode }).catch(() => {})}
          />
        </div>
      )}
      <RoomCapacity />
      {!rules.is_host && (
        <BackdropEntry
          isHost={false}
          starHost={rules.star_host}
          presetId={rules.backdrop_preset}
          hasImage={rules.backdrop_has_image}
          hidden={rules.backdrop_hidden}
          canReport={rules.backdrop_can_report}
          convId={rules.backdrop_conv_id}
        />
      )}
    </div>
  );
});

export const RoomTuning = memo(function RoomTuning() {
  const t = useT();
  const isHost = useSlice('ui.chat_room_header', (h) => h?.is_host ?? false);
  const [open, setOpen] = useState(false);
  const label = isHost ? t('chRmPerksTuning') : t('tgCrossfade');

  return (
    <RoomPopover
      open={open}
      onOpenChange={setOpen}
      width={260}
      trigger={
        <button
          type="button"
          data-ui="room-tuning"
          title={label}
          aria-label={label}
          aria-expanded={open}
          onClick={() => setOpen((v) => !v)}
          className="ch-rm-icon-btn"
        >
          <SlidersIcon size={13} />
        </button>
      }
    >
      <RoomTuningBody />
    </RoomPopover>
  );
});
