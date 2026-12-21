import { type MouseEvent, memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatStored } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useLang, useT } from '../../i18n';
import { CheckIcon, CloudOffIcon, EyeIcon, formatBytes, TrashIcon } from '../../ui';
import { BlurImage } from '../media/BlurImage';
import { tPlural } from '../threadFormat';

const MediaTileInner = memo(function MediaTileInner({ item }: { item: ChatStored }) {
  const t = useT();
  const lang = useLang();
  const picked = useSlice(`ui_chat_storage_pick:${item.id}`, (v) => Boolean(v));
  const [loadedSrc, setLoadedSrc] = useState<string | null>(null);
  const [failedSrc, setFailedSrc] = useState<string | null>(null);
  const loaded = loadedSrc === item.thumb;
  const failed = failedSrc === item.thumb;

  const lost = item.state === 'lost';
  const sizeStr = formatBytes(item.bytes, lang);
  const dateStr = new Intl.DateTimeFormat(lang, {
    day: 'numeric',
    month: 'short',
  }).format(item.at);

  const kindTag =
    item.kind === 'avatar'
      ? t('chStoTileKindAvatar')
      : item.kind === 'backdrop'
        ? t('chStoTileKindBackdrop')
        : null;

  const chatsLabel =
    item.chats === 0
      ? t('chStoTileUnsent')
      : tPlural(
          t,
          lang,
          item.chats,
          'chStoTileChatsOne',
          'chStoTileChatsFew',
          'chStoTileChatsOther',
        );

  const onClick = (e: MouseEvent<HTMLButtonElement>) => {
    void rpc('ui.chat_storage_pick', { id: item.id, shift: e.shiftKey }).catch(() => {});
  };

  return (
    <div
      data-ui="chat-storage-tile"
      data-selected={picked ? '' : undefined}
      className={picked ? 'ch-sto-tile is-picked' : 'ch-sto-tile'}
    >
      <button
        type="button"
        aria-pressed={picked}
        aria-label={t('chStoTileLabel', { size: sizeStr, date: dateStr })}
        onClick={onClick}
        className="ch-sto-tile__hit"
      >
        {lost ? (
          <div className="ch-sto-tile__lost">
            <CloudOffIcon size={20} />
            <span>{t('chStoTileUnavailable')}</span>
          </div>
        ) : (
          <>
            <BlurImage src={item.placeholder} covered={loaded} />
            {!failed ? (
              <img
                src={item.thumb}
                alt=""
                draggable={false}
                decoding="async"
                loading="lazy"
                onLoad={() => setLoadedSrc(item.thumb)}
                onError={() => setFailedSrc(item.thumb)}
                className={loaded ? 'ch-sto-tile__img is-ready' : 'ch-sto-tile__img'}
              />
            ) : (
              <div className="ch-sto-tile__lost">
                <span>{t('chStoTileFailed')}</span>
              </div>
            )}
          </>
        )}

        <span className={picked ? 'ch-sto-tile__check is-on' : 'ch-sto-tile__check'}>
          {picked && <CheckIcon size={11} />}
        </span>

        {kindTag && <span className="ch-sto-tile__kind">{kindTag}</span>}

        <div className="ch-sto-tile__foot">
          <span className="ch-sto-tile__size">{sizeStr}</span>
          <span className="ch-sto-tile__chats">{chatsLabel}</span>
        </div>
      </button>

      <div className="ch-sto-tile__acts">
        {!lost && (
          <button
            type="button"
            title={t('chGalViewLabel')}
            aria-label={t('chGalViewLabel')}
            onClick={(e) => {
              e.stopPropagation();
              void rpc('ui.chat_viewer_open_storage', { media_id: item.id }).catch(() => {});
            }}
            className="ch-sto-tile__act"
          >
            <EyeIcon size={12} />
          </button>
        )}
        <button
          type="button"
          title={t('chStoDelAction')}
          aria-label={t('chStoDelAction')}
          onClick={(e) => {
            e.stopPropagation();
            void rpc('ui.chat_storage_delete_open', { ids: [item.id] }).catch(() => {});
          }}
          className="ch-sto-tile__act is-danger"
        >
          <TrashIcon size={12} />
        </button>
      </div>
    </div>
  );
});

export const MediaTile = memo(function MediaTile({ item }: { item: ChatStored }) {
  return (
    <ProfileScope id={`chat-storage-tile:${item.id}`}>
      <MediaTileInner item={item} />
    </ProfileScope>
  );
});
