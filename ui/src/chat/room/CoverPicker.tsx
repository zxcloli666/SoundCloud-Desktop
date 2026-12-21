import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { ChevronRightIcon, ImageIcon, imageProxyUrl, StarIcon } from '../../ui';
import { accentColor } from './accents';
import { CoverPickerBody } from './CoverPickerBody';
import { RoomPopover } from './RoomPopover';

export const RoomCover = memo(function RoomCover({ starHost }: { starHost: boolean }) {
  const t = useT();
  const open = useSlice('ui.chat_room_cover', (c) => c?.open ?? false);
  const coverRaw = useSlice('ui.chat_room_sleeve', (s) => s?.cover_raw ?? null);
  const accentIndex = useSlice('ui.chat_room_sleeve', (s) => s?.accent_index ?? null);
  const thumb = imageProxyUrl(coverRaw, 't67x67');
  const accent = accentIndex !== null ? accentColor(accentIndex) : null;
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);

  const setOpen = (next: boolean) => {
    void rpc(next ? 'ui.chat_room_cover_open' : 'ui.chat_room_cover_close').catch(() => {});
  };

  return (
    <RoomPopover
      open={open}
      onOpenChange={setOpen}
      width={300}
      trigger={
        <button
          type="button"
          data-ui="room-cover"
          aria-haspopup="dialog"
          onClick={() => setOpen(!open)}
          className="ch-rm-rule-row"
        >
          <span
            className="ch-rm-cover-ico"
            style={accent ? { boxShadow: `0 0 0 1.5px ${accent}` } : undefined}
          >
            {thumb && brokenSrc !== thumb ? (
              <img src={thumb} alt="" onError={() => setBrokenSrc(thumb)} />
            ) : (
              <ImageIcon size={11} />
            )}
          </span>
          <span className="ch-rm-rule-label">{t('chRmPerksCoverTitle')}</span>
          {!starHost && (
            <span className="ch-rm-star-mark">
              <StarIcon size={9} filled />
            </span>
          )}
          <span className="ch-rm-muted-ico">
            <ChevronRightIcon size={13} />
          </span>
        </button>
      }
    >
      <CoverPickerBody onClose={() => setOpen(false)} />
    </RoomPopover>
  );
});
