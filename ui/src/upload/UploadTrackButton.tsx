import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { LoaderIcon, UploadIcon } from '../ui';
import './UploadDialog.css';

type ButtonSnap = { busy: boolean; percent: number };
const sameSnap = (a: ButtonSnap, b: ButtonSnap) => a.busy === b.busy && a.percent === b.percent;

const UploadButtonProgress = memo(function UploadButtonProgress({ id }: { id: string }) {
  const t = useT();
  const snap = useSlice(
    `upload:${id}`,
    (u): ButtonSnap => {
      const busy = u?.phase === 'sending' || u?.phase === 'processing';
      const pct = u && u.total > 0 ? Math.round((u.sent / u.total) * 100) : 0;
      return { busy, percent: u?.phase === 'processing' ? 100 : pct };
    },
    sameSnap,
  );

  return (
    <>
      {snap.busy && (
        <span
          aria-hidden="true"
          className="up-trigger__fill"
          style={{ width: `${snap.percent}%` }}
        />
      )}
      <span className="up-trigger__inner">
        {snap.busy ? <LoaderIcon size={14} className="sw-spin" /> : <UploadIcon size={14} />}
        <span>{snap.busy ? t('upButtonBusy', { percent: snap.percent }) : t('upButton')}</span>
      </span>
    </>
  );
});

export const UploadTrackButton = memo(function UploadTrackButton() {
  const t = useT();
  const activeId = useSlice('ui.upload_dialog', (d) => d?.active_id ?? null);

  return (
    <button
      type="button"
      onClick={() => void rpc('ui.set_upload_open', { open: true }).catch(() => {})}
      className="up-trigger"
    >
      {activeId ? (
        <UploadButtonProgress id={activeId} />
      ) : (
        <span className="up-trigger__inner">
          <UploadIcon size={14} />
          <span>{t('upButton')}</span>
        </span>
      )}
    </button>
  );
});
