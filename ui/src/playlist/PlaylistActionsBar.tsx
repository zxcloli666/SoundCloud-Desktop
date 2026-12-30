import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { ExportEffects, ExportFormat, PlaylistHeroView } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  CopyIcon,
  formatCount,
  GlobeIcon,
  HeartIcon,
  ImagePlusIcon,
  LockIcon,
  PauseIcon,
  PencilIcon,
  PinIcon,
  PlayIcon,
  SaveCollectionMenu,
  SendIcon,
  ShuffleIcon,
  TrashIcon,
} from '../ui';
import { ArrangeBtn, CopyLinkBtn } from './PlaylistRailButtons';

const PlaylistPlayBtn = memo(function PlaylistPlayBtn() {
  const t = useT();
  const playing = useSlice('ui.playlist_play', (p) => p?.playing_from ?? false);
  return (
    <button
      type="button"
      onClick={() => void rpc('ui.playlist_play_all', { shuffle: false }).catch(() => {})}
      className="pl-act-play"
    >
      <span className="pl-act-play__ic">
        {playing ? <PauseIcon size={14} /> : <PlayIcon size={14} />}
      </span>
      <span>{playing ? t('pause') : t('plPlayAll')}</span>
    </button>
  );
});

const PlaylistLikeLeaf = memo(function PlaylistLikeLeaf() {
  const t = useT();
  const like = useSlice('ui.playlist_like', (l) => l);
  const liked = like?.liked ?? false;
  const count = like?.count;
  return (
    <button
      type="button"
      data-ui="like-button"
      aria-pressed={liked}
      title={count == null ? t('albSaveHint') : t('like')}
      onClick={() => void rpc('ui.playlist_toggle_like').catch(() => {})}
      className={liked ? 'pl-act-pill is-liked' : 'pl-act-pill'}
    >
      <HeartIcon size={15} filled={liked} />
      <span>{count == null ? (liked ? t('albSaved') : t('albSave')) : formatCount(count)}</span>
    </button>
  );
});

const PlaylistSaveLeaf = memo(function PlaylistSaveLeaf() {
  const t = useT();
  const onCacheStart = useCallback(() => {
    void rpc('ui.playlist_save_cache').catch(() => {});
  }, []);
  const onCacheCancel = useCallback(() => {
    void rpc('ui.playlist_cancel_cache').catch(() => {});
  }, []);
  const onExportStart = useCallback(
    (format: ExportFormat, effects?: ExportEffects) => {
      void rpc('ui.playlist_export', {
        format,
        effects,
        dialog: { title: t('savePickFolder') },
      }).catch(() => {});
    },
    [t],
  );
  const onExportCancel = useCallback(() => {
    void rpc('ui.playlist_cancel_export').catch(() => {});
  }, []);

  return (
    <SaveCollectionMenu
      sliceKey="ui.playlist_save"
      variant="rail"
      onCacheStart={onCacheStart}
      onCacheCancel={onCacheCancel}
      onExportStart={onExportStart}
      onExportCancel={onExportCancel}
    />
  );
});

export const PlaylistActionsBar = memo(function PlaylistActionsBar({
  hero,
  onEdit,
  onChangeCover,
  onDupes,
  onDelete,
  onShare,
}: {
  hero: PlaylistHeroView;
  onEdit: () => void;
  onChangeCover: () => void;
  onDupes: () => void;
  onDelete: () => void;
  onShare: () => void;
}) {
  const t = useT();
  const isPrivate = hero.sharing === 'private';
  const sharingLabel = isPrivate ? t('plMakePublic') : t('plMakePrivate');
  const dupesLabel = hero.can_arrange ? t('plDupes') : t('plDupesWait');

  return (
    <div className="pl-acts">
      <PlaylistPlayBtn />

      <button
        type="button"
        onClick={() => void rpc('ui.playlist_play_all', { shuffle: true }).catch(() => {})}
        title={t('plShuffle')}
        className="pl-act-pill"
      >
        <ShuffleIcon size={14} />
        <span>{t('plShuffle')}</span>
      </button>

      <PlaylistLikeLeaf />

      <div className="pl-rail">
        <button
          type="button"
          onClick={() => void rpc('ui.playlist_toggle_pin').catch(() => {})}
          title={hero.is_pinned ? t('unpinPlaylist') : t('pinPlaylist')}
          aria-label={hero.is_pinned ? t('unpinPlaylist') : t('pinPlaylist')}
          className={hero.is_pinned ? 'pl-rail__btn is-pinned' : 'pl-rail__btn'}
        >
          <PinIcon size={16} />
        </button>

        <CopyLinkBtn url={hero.permalink_url} />

        {hero.can_share && (
          <button
            type="button"
            onClick={onShare}
            title={t('shareAction')}
            aria-label={t('shareAction')}
            className="pl-rail__btn"
          >
            <SendIcon size={16} />
          </button>
        )}

        <PlaylistSaveLeaf />

        {hero.is_owner && (
          <>
            <span className="pl-rail__sep" aria-hidden="true" />
            <button
              type="button"
              onClick={onEdit}
              title={t('plEdit')}
              aria-label={t('plEdit')}
              className="pl-rail__btn"
            >
              <PencilIcon size={15} />
            </button>
            <button
              type="button"
              onClick={onChangeCover}
              title={t('plCoverChange')}
              aria-label={t('plCoverChange')}
              className="pl-rail__btn"
            >
              <ImagePlusIcon size={15} />
            </button>
            <ArrangeBtn disabled={!hero.can_arrange} />
            <button
              type="button"
              disabled={!hero.can_arrange}
              onClick={onDupes}
              title={dupesLabel}
              aria-label={dupesLabel}
              className="pl-rail__btn"
            >
              <CopyIcon size={15} />
            </button>
            <button
              type="button"
              onClick={() =>
                void rpc('ui.playlist_set_sharing', {
                  sharing: isPrivate ? 'public' : 'private',
                }).catch(() => {})
              }
              title={sharingLabel}
              aria-label={sharingLabel}
              className={isPrivate ? 'pl-rail__btn is-private' : 'pl-rail__btn'}
            >
              {isPrivate ? <LockIcon size={15} /> : <GlobeIcon size={15} />}
            </button>
            <button
              type="button"
              onClick={onDelete}
              title={t('plDelete')}
              aria-label={t('plDelete')}
              className="pl-rail__btn is-danger"
            >
              <TrashIcon size={16} />
            </button>
          </>
        )}
      </div>
    </div>
  );
});
