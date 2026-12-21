import { memo, useCallback, useRef, useState } from 'react';
import { rpc } from '../core';
import type { LibraryOrderSection, TrackSort } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  ArrowUpDownIcon,
  Button,
  CheckIcon,
  Chip,
  Menu,
  MenuItem,
  MenuSeparator,
  Modal,
  RotateCcwIcon,
} from '../ui';

const SORT_GROUPS: ReadonlyArray<ReadonlyArray<{ id: TrackSort; label: MessageKey }>> = [
  [
    { id: 'default', label: 'libSortDefault' },
    { id: 'reverse', label: 'libSortReverse' },
  ],
  [
    { id: 'released', label: 'libSortReleased' },
    { id: 'plays', label: 'libSortPlays' },
    { id: 'likes', label: 'libSortLikes' },
    { id: 'reposts', label: 'libSortReposts' },
  ],
  [
    { id: 'title', label: 'libSortTitle' },
    { id: 'artist', label: 'libSortArtist' },
    { id: 'duration', label: 'libSortDuration' },
  ],
];

const SORT_LABEL: Record<TrackSort, MessageKey> = {
  default: 'libSortDefault',
  reverse: 'libSortReverse',
  released: 'libSortReleased',
  plays: 'libSortPlays',
  likes: 'libSortLikes',
  reposts: 'libSortReposts',
  title: 'libSortTitle',
  artist: 'libSortArtist',
  duration: 'libSortDuration',
};

export const ResetOrderDialog = memo(function ResetOrderDialog({
  open,
  section,
  onClose,
}: {
  open: boolean;
  section: LibraryOrderSection;
  onClose: () => void;
}) {
  const t = useT();
  const [busy, setBusy] = useState(false);

  const confirm = useCallback(() => {
    setBusy(true);
    void rpc('ui.library_reset_order', { section })
      .catch(() => {})
      .finally(() => {
        setBusy(false);
        onClose();
      });
  }, [onClose, section]);

  return (
    <Modal
      open={open}
      title={t('libResetOrderTitle')}
      subtitle={t('libResetOrderDesc')}
      closeLabel={t('close')}
      onClose={onClose}
      footer={
        <>
          <Button size="sm" onClick={onClose}>
            {t('cancel')}
          </Button>
          <Button size="sm" variant="primary" disabled={busy} onClick={confirm}>
            {t('libResetOrder')}
          </Button>
        </>
      }
    >
      <div />
    </Modal>
  );
});

export const LikesSortMenu = memo(function LikesSortMenu({
  sort,
  online,
}: {
  sort: TrackSort;
  online: boolean;
}) {
  const t = useT();
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const [openAtSort, setOpenAtSort] = useState<TrackSort | null>(null);
  const [resetOpen, setResetOpen] = useState(false);

  if (openAtSort !== null && openAtSort !== sort) {
    setOpenAtSort(null);
  }
  const open = openAtSort === sort;

  const toggle = useCallback(() => {
    setOpenAtSort((prev) => (prev === sort ? null : sort));
  }, [sort]);

  const close = useCallback(() => setOpenAtSort(null), []);

  const pickSort = useCallback(
    (next: TrackSort) => {
      if (next === sort) {
        setOpenAtSort(null);
        return;
      }
      void rpc('settings.patch', { likes_sort: next }).catch(() => {
        setOpenAtSort(null);
      });
    },
    [sort],
  );

  return (
    <>
      <Chip
        ref={triggerRef}
        icon={<ArrowUpDownIcon size={14} />}
        label={sort === 'default' ? t('libSort') : t(SORT_LABEL[sort])}
        active={sort !== 'default'}
        onClick={toggle}
      />
      <Menu open={open} anchorRef={triggerRef} align="end" ariaLabel={t('libSort')} onClose={close}>
        {SORT_GROUPS.map((group, gi) => (
          <div key={gi}>
            {gi > 0 && <MenuSeparator />}
            {group.map((opt) => (
              <MenuItem
                key={opt.id}
                label={t(opt.label)}
                active={sort === opt.id}
                right={sort === opt.id ? <CheckIcon size={13} /> : undefined}
                onClick={() => pickSort(opt.id)}
              />
            ))}
          </div>
        ))}
        {online && (
          <>
            <MenuSeparator />
            <MenuItem
              icon={<RotateCcwIcon size={13} />}
              label={t('libResetOrder')}
              onClick={() => {
                setOpenAtSort(null);
                setResetOpen(true);
              }}
            />
          </>
        )}
      </Menu>
      <ResetOrderDialog open={resetOpen} section="likes" onClose={() => setResetOpen(false)} />
    </>
  );
});
