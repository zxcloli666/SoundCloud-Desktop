import { memo, useState } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../../core';
import type { ChatStorageThumbView } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { Button, CloseIcon, CloudOffIcon, formatBytes, TrashIcon } from '../../ui';
import { tPlural } from '../threadFormat';
import { storageErrorKey } from './storageUtils';

const ThumbFanImage = memo(function ThumbFanImage({ src }: { src: string }) {
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  if (!src || brokenSrc === src) {
    return (
      <span className="ch-sto-fan__lost">
        <CloudOffIcon size={16} />
      </span>
    );
  }
  return <img src={src} alt="" draggable={false} onError={() => setBrokenSrc(src)} />;
});

function ThumbFan({ thumbs }: { thumbs: readonly ChatStorageThumbView[] }) {
  if (thumbs.length === 0) return null;
  const shown = thumbs.slice(0, 4);
  return (
    <div className="ch-sto-fan" aria-hidden="true">
      {shown.map((th, i) => (
        <div
          key={th.id}
          className="ch-sto-fan__card"
          style={{
            transform: `translateX(${(i - (shown.length - 1) / 2) * 16}px) rotate(${(i - (shown.length - 1) / 2) * 5}deg)`,
            zIndex: shown.length - i,
          }}
        >
          {th.lost ? (
            <span className="ch-sto-fan__lost">
              <CloudOffIcon size={16} />
            </span>
          ) : (
            <ThumbFanImage src={th.thumb} />
          )}
        </div>
      ))}
    </div>
  );
}

export const DeleteConfirmDialog = memo(function DeleteConfirmDialog() {
  const t = useT();
  const lang = useLang();
  const confirm = useSlice('ui.chat_media_overlays', (o) => o?.delete_confirm ?? null);
  if (!confirm) return null;

  const title = tPlural(
    t,
    lang,
    confirm.count,
    'chStoDelTitleOne',
    'chStoDelTitleFew',
    'chStoDelTitleOther',
  );
  const countWord = tPlural(
    t,
    lang,
    confirm.count,
    'chStoDelCountOne',
    'chStoDelCountFew',
    'chStoDelCountOther',
  );
  const chatsWord = tPlural(
    t,
    lang,
    confirm.chat_reach,
    'chStoDelChatsOne',
    'chStoDelChatsFew',
    'chStoDelChatsOther',
  );
  const warn = tPlural(
    t,
    lang,
    confirm.count,
    'chStoDelWarnOne',
    'chStoDelWarnFew',
    'chStoDelWarnOther',
  );
  const close = () => {
    if (!confirm.busy) void rpc('ui.chat_storage_delete_close').catch(() => {});
  };

  const retryLabel =
    confirm.cooldown_left_s > 0
      ? tPlural(
          t,
          lang,
          confirm.cooldown_left_s,
          'chStoRetryInOne',
          'chStoRetryInFew',
          'chStoRetryInOther',
        )
      : t('chStoDelConfirm');

  return createPortal(
    <div
      role="dialog"
      aria-modal="true"
      aria-label={title}
      data-ui="chat-storage-delete-dialog"
      className="ch-sto-modal-bg"
      onClick={(e) => {
        if (e.target === e.currentTarget) close();
      }}
    >
      <div className="ch-sto-modal">
        <div className="ch-sto-modal__head">
          <h3>{title}</h3>
          <button
            type="button"
            aria-label={t('chStoClose')}
            disabled={confirm.busy}
            onClick={close}
            className="ch-icon-round"
          >
            <CloseIcon size={14} />
          </button>
        </div>

        <ThumbFan thumbs={confirm.thumbs} />

        <div className="ch-sto-modal__stats">
          <div className="ch-sto-modal__stat">
            <strong>{confirm.count}</strong>
            <span>{countWord}</span>
          </div>
          <div className="ch-sto-modal__stat">
            <strong>{formatBytes(confirm.bytes, lang)}</strong>
            <span>{t('chStoDelSize')}</span>
          </div>
          <div className="ch-sto-modal__stat">
            <strong>
              {confirm.chat_reach === 0
                ? '—'
                : `${confirm.chat_reach}${confirm.chat_reach_plus ? '+' : ''}`}
            </strong>
            <span>{confirm.chat_reach === 0 ? t('chStoTileUnsent') : chatsWord}</span>
          </div>
        </div>

        <p className="ch-sto-modal__warn">{warn}</p>

        {confirm.error && (
          <p role="alert" className="ch-sto-modal__err">
            {t(storageErrorKey(confirm.error))}
          </p>
        )}

        <div className="ch-sto-modal__acts">
          <Button variant="default" size="sm" disabled={confirm.busy} onClick={close}>
            {t('chStoCancel')}
          </Button>
          <Button
            variant="danger"
            size="sm"
            disabled={confirm.busy || confirm.cooldown_left_s > 0}
            icon={<TrashIcon size={13} />}
            onClick={() => void rpc('ui.chat_storage_delete_confirm').catch(() => {})}
          >
            {retryLabel}
          </Button>
        </div>
      </div>
    </div>,
    document.body,
  );
});
