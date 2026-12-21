import { memo } from 'react';
import { rpc } from '../core';
import type { CoverChange } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { CloseIcon, ImagePlusIcon, RotateCcwIcon, TriangleAlertIcon, UploadIcon } from '../ui';
import type { CoverFrame } from './CoverEditorModal';

export const COVER_MIN = 300;
const COVER_MAX = 1000;
export const COVER_TYPES = 'image/jpeg,image/png,image/webp';

function coverErrorKey(problem: CoverChange['problem']): MessageKey {
  switch (problem) {
    case 'too_small':
      return 'plCoverTooSmall';
    case 'too_large':
      return 'plCoverTooLarge';
    case 'unsupported':
      return 'plCoverUnsupported';
    case 'unreadable':
      return 'plCoverUnreadable';
    default:
      return 'plCoverNotSaved';
  }
}

export async function loadCoverImage(file: File): Promise<{
  url: string;
  image: HTMLImageElement;
  size: { width: number; height: number };
}> {
  const url = URL.createObjectURL(file);
  try {
    const image = new Image();
    image.decoding = 'async';
    await new Promise<void>((resolve, reject) => {
      image.onload = () => resolve();
      image.onerror = () => reject(new Error('unreadable'));
      image.src = url;
    });
    return { url, image, size: { width: image.naturalWidth, height: image.naturalHeight } };
  } catch (err) {
    URL.revokeObjectURL(url);
    throw err;
  }
}

export function renderCoverDataUrl(image: HTMLImageElement, frame: CoverFrame): string {
  const side = Math.round(Math.min(COVER_MAX, frame.side));
  const canvas = document.createElement('canvas');
  canvas.width = side;
  canvas.height = side;
  const ctx = canvas.getContext('2d');
  if (!ctx) throw new Error('canvas');
  ctx.drawImage(
    image,
    frame.x - frame.side / 2,
    frame.y - frame.side / 2,
    frame.side,
    frame.side,
    0,
    0,
    side,
    side,
  );
  return canvas.toDataURL('image/jpeg', 0.92);
}

export const CoverBadge = memo(function CoverBadge({
  urn,
  change,
  onPick,
}: {
  urn: string;
  change: CoverChange;
  onPick: () => void;
}) {
  const t = useT();
  if (change.phase === 'failed') {
    const isImgErr =
      change.problem === 'too_small' ||
      change.problem === 'too_large' ||
      change.problem === 'unsupported' ||
      change.problem === 'unreadable';
    return (
      <span
        data-ui="playlist-cover-state"
        data-state="failed"
        role="alert"
        className="pl-cov-badge"
      >
        <TriangleAlertIcon size={12} />
        <span className="pl-cov-badge__txt">{t(coverErrorKey(change.problem))}</span>
        <button
          type="button"
          className="pl-cov-badge__btn"
          onClick={
            isImgErr ? onPick : () => void rpc('library.cover_retry', { urn }).catch(() => {})
          }
          title={isImgErr ? t('plCoverPickAnother') : t('retry')}
          aria-label={isImgErr ? t('plCoverPickAnother') : t('retry')}
        >
          {isImgErr ? <ImagePlusIcon size={12} /> : <RotateCcwIcon size={12} />}
        </button>
        <button
          type="button"
          className="pl-cov-badge__btn"
          onClick={() => void rpc('library.cover_drop', { urn }).catch(() => {})}
          title={t('close')}
          aria-label={t('close')}
        >
          <CloseIcon size={10} />
        </button>
      </span>
    );
  }
  const sending = change.phase === 'sending';
  return (
    <span
      data-ui="playlist-cover-state"
      data-state={change.phase}
      role="status"
      className="pl-cov-badge pl-cov-badge--sync"
    >
      {sending ? <span className="ui-save-spin" aria-hidden="true" /> : <UploadIcon size={12} />}
      <span>{sending ? t('plCoverSending') : t('plCoverSyncing')}</span>
    </span>
  );
});
