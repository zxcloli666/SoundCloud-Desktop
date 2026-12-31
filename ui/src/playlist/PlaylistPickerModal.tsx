import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import {
  Button,
  CheckIcon,
  GlobeIcon,
  imageProxyUrl,
  LockIcon,
  Modal,
  MusicNoteIcon,
  PlusIcon,
  SafeImg,
  SearchIcon,
} from '../ui';
import './PlaylistPickerModal.css';

export const PlaylistPickerModal = memo(function PlaylistPickerModal() {
  const t = useT();
  const view = useSlice('ui.playlist_picker', (s) => s);
  const [creatingMode, setCreatingMode] = useState(false);
  const [newTitle, setNewTitle] = useState('');
  const [isPublic, setIsPublic] = useState(true);

  useEffect(() => {
    if (!view?.open) {
      setCreatingMode(false);
      setNewTitle('');
      setIsPublic(true);
    }
  }, [view?.open]);

  if (!view?.open) return null;

  const close = () => void rpc('ui.picker_close').catch(() => {});
  const trackCover = imageProxyUrl(view.track_cover, 't200x200');

  const submitCreate = async () => {
    const title = newTitle.trim();
    if (!title || view.creating) return;
    try {
      await rpc('ui.picker_create', { title, sharing: isPublic ? 'public' : 'private' });
      setCreatingMode(false);
      setNewTitle('');
    } catch {}
  };

  return (
    <Modal
      open={view.open}
      title={t('addToPlaylist')}
      closeLabel={t('close')}
      onClose={close}
      width={440}
    >
      <div className="pl-picker" data-ui="playlist-picker">
        <div className="pl-picker__track">
          <span className="pl-picker__track-art">
            <SafeImg
              src={trackCover}
              alt=""
              decoding="async"
              className="pl-picker__img"
              fallback={<MusicNoteIcon size={16} />}
            />
          </span>
          <div className="pl-picker__track-meta">
            <span className="pl-picker__track-title">
              {view.track_count > 1
                ? t('plTracksCount', { count: view.track_count })
                : view.track_title}
            </span>
            <span className="pl-picker__track-artist">
              {view.track_count > 1 ? view.track_title : view.track_artist}
            </span>
          </div>
        </div>

        <div className="pl-picker__bar">
          <div className="pl-picker__search">
            <span className="pl-picker__search-icon" aria-hidden="true">
              <SearchIcon size={13} />
            </span>
            <input
              type="text"
              data-ui="playlist-picker-search"
              value={view.query}
              onChange={(e) =>
                void rpc('ui.picker_set_query', { query: e.target.value }).catch(() => {})
              }
              placeholder={t('plFindOrCreate')}
              className="pl-picker__input"
            />
          </div>
          <Button
            variant={creatingMode ? 'primary' : 'ghost'}
            size="sm"
            data-ui="playlist-picker-create"
            icon={<PlusIcon size={13} />}
            onClick={() => setCreatingMode((v) => !v)}
          >
            {t('plNewPlaylist')}
          </Button>
        </div>

        {creatingMode && (
          <div className="pl-picker__create" data-ui="playlist-picker-new">
            <input
              type="text"
              value={newTitle}
              onChange={(e) => setNewTitle(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') void submitCreate();
              }}
              placeholder={t('plPlaylistName')}
              className="pl-picker__create-input"
              maxLength={120}
            />
            <div className="pl-picker__create-foot">
              <button
                type="button"
                data-ui="playlist-picker-sharing"
                className="pl-picker__vis"
                onClick={() => setIsPublic((v) => !v)}
              >
                {isPublic ? <GlobeIcon size={13} /> : <LockIcon size={13} />}
                <span>{isPublic ? t('plPublic') : t('plPrivate')}</span>
              </button>
              <Button
                variant="primary"
                size="sm"
                disabled={!newTitle.trim() || view.creating}
                onClick={() => void submitCreate()}
              >
                {view.creating ? (
                  <span className="ui-save-spin" aria-hidden="true" />
                ) : (
                  t('plCreate')
                )}
              </Button>
            </div>
          </div>
        )}

        <div className="pl-picker__list" data-ui="playlist-picker-list">
          {view.loading && view.playlists.length === 0 ? (
            <div className="pl-picker__empty">
              <span className="ui-save-spin" aria-hidden="true" />
            </div>
          ) : view.playlists.length === 0 ? (
            <div className="pl-picker__empty">{t('plEmptyCrate')}</div>
          ) : (
            view.playlists.map((pl) => {
              const cover = imageProxyUrl(pl.cover_raw, 't200x200');
              return (
                <button
                  key={pl.urn}
                  type="button"
                  data-ui="playlist-picker-row"
                  data-active={pl.inside ? 'true' : undefined}
                  disabled={pl.busy}
                  className={pl.inside ? 'pl-picker__row is-inside' : 'pl-picker__row'}
                  onClick={() => void rpc('ui.picker_toggle', { playlist: pl.urn }).catch(() => {})}
                >
                  <span className="pl-picker__row-art">
                    <SafeImg
                      src={cover}
                      alt=""
                      decoding="async"
                      className="pl-picker__img"
                      fallback={<MusicNoteIcon size={13} />}
                    />
                  </span>
                  <span className="pl-picker__row-meta">
                    <span className="pl-picker__row-title">{pl.title}</span>
                    <span className="pl-picker__row-sub">
                      {t('plTracksCount', { count: pl.track_count })}
                      {pl.sharing === 'private' ? ` · ${t('plPrivate')}` : ''}
                    </span>
                  </span>
                  <span className="pl-picker__row-check">
                    {pl.busy ? (
                      <span className="ui-save-spin" aria-hidden="true" />
                    ) : pl.inside ? (
                      <CheckIcon size={14} />
                    ) : (
                      <PlusIcon size={14} />
                    )}
                  </span>
                </button>
              );
            })
          )}
          {view.more && (
            <Button
              variant="ghost"
              size="sm"
              onClick={() => void rpc('ui.picker_more').catch(() => {})}
            >
              {t('plFindLoading')}
            </Button>
          )}
        </div>

        <div className="pl-picker__place" data-ui="playlist-picker-place" data-value={view.place}>
          <span className="pl-picker__place-lbl">{t('plPlace')}</span>
          <div className="pl-picker__seg">
            <button
              type="button"
              className={
                view.place === 'start' ? 'pl-picker__seg-btn is-active' : 'pl-picker__seg-btn'
              }
              onClick={() => void rpc('ui.picker_set_place', { place: 'start' }).catch(() => {})}
            >
              {t('plPlaceStart')}
            </button>
            <button
              type="button"
              className={
                view.place === 'end' ? 'pl-picker__seg-btn is-active' : 'pl-picker__seg-btn'
              }
              onClick={() => void rpc('ui.picker_set_place', { place: 'end' }).catch(() => {})}
            >
              {t('plPlaceEnd')}
            </button>
          </div>
        </div>
      </div>
    </Modal>
  );
});
