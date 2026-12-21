import { memo, useEffect, useState } from 'react';
import { rpc } from '../core';
import type { PlaylistDuplicateGroup, PlaylistDuplicateItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  Button,
  CheckIcon,
  CircleCheckIcon,
  formatTime,
  imageProxyUrl,
  Modal,
  MusicNoteIcon,
  SafeImg,
  TrackRating,
} from '../ui';

function DupeLine({ item }: { item: PlaylistDuplicateItem }) {
  const cover = imageProxyUrl(item.cover_raw, 't200x200');
  return (
    <>
      <span className="pl-dupe__art">
        <SafeImg
          src={cover}
          alt=""
          decoding="async"
          className="pl-dupe__img"
          fallback={<MusicNoteIcon size={12} />}
        />
      </span>
      <span className="pl-dupe__info">
        <span className="pl-dupe__title">{item.title}</span>
        <span className="pl-dupe__artist">{item.artist}</span>
      </span>
      <TrackRating rating={item.rating} hasVideo={item.has_video} />
      <span className="pl-dupe__dur">{formatTime(item.duration_ms / 1000)}</span>
    </>
  );
}

export const DuplicatesModal = memo(function DuplicatesModal({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const t = useT();
  const [groups, setGroups] = useState<PlaylistDuplicateGroup[]>([]);
  const [kept, setKept] = useState<Set<number>>(new Set());
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (!open) return;
    setKept(new Set());
    setLoading(true);
    void rpc('ui.playlist_duplicates')
      .then((res) => setGroups(res ?? []))
      .catch(() => setGroups([]))
      .finally(() => setLoading(false));
  }, [open]);

  const toggle = (idx: number) =>
    setKept((cur) => {
      const next = new Set(cur);
      if (!next.delete(idx)) next.add(idx);
      return next;
    });

  const removed = groups
    .flatMap((g) => g.copies.map((c) => c.index))
    .filter((idx) => !kept.has(idx));

  const confirm = () => {
    onClose();
    if (removed.length > 0) {
      void rpc('ui.playlist_drop_duplicates', { indices: removed }).catch(() => {});
    }
  };

  return (
    <Modal
      open={open}
      title={t('plDupes')}
      subtitle={t('plDupesHint')}
      closeLabel={t('close')}
      onClose={onClose}
      width={480}
      footer={
        groups.length > 0 ? (
          <>
            <Button variant="ghost" size="md" onClick={onClose}>
              {t('cancel')}
            </Button>
            <Button variant="warn" size="md" disabled={removed.length === 0} onClick={confirm}>
              {t('plDupesRemove', { count: removed.length })}
            </Button>
          </>
        ) : (
          <Button variant="ghost" size="md" onClick={onClose}>
            {t('close')}
          </Button>
        )
      }
    >
      {loading ? (
        <div className="pl-dupe-empty">
          <span className="ui-save-spin" aria-hidden="true" />
        </div>
      ) : groups.length === 0 ? (
        <div className="pl-dupe-empty is-ok">
          <CircleCheckIcon size={32} />
          <p>{t('plDupesNone')}</p>
        </div>
      ) : (
        <div className="pl-dupe-groups">
          {groups.map((group) => (
            <div key={group.copies[0]?.index ?? group.keep.urn} className="pl-dupe-group">
              <div className="pl-dupe-row">
                <DupeLine item={group.keep} />
                <span className="pl-dupe__keep" title={t('plDupesKeep')}>
                  <CheckIcon size={12} />
                </span>
              </div>
              {group.copies.map((copy) => {
                const drop = !kept.has(copy.index);
                return (
                  <button
                    key={copy.index}
                    type="button"
                    role="checkbox"
                    aria-checked={drop}
                    onClick={() => toggle(copy.index)}
                    className={drop ? 'pl-dupe-row is-drop' : 'pl-dupe-row is-kept'}
                  >
                    <DupeLine item={copy} />
                    <span className="pl-dupe__kind">
                      {copy.same_track ? t('plDupesSame') : t('plDupesSimilar')}
                    </span>
                    <span className={drop ? 'pl-dupe__chk is-on' : 'pl-dupe__chk'}>
                      <CheckIcon size={12} />
                    </span>
                  </button>
                );
              })}
            </div>
          ))}
        </div>
      )}
    </Modal>
  );
});
