import { memo, useCallback, useEffect, useState } from 'react';
import { createPortal } from 'react-dom';
import { useT } from '../i18n';
import { CheckIcon, CloseIcon, CopyIcon, DownloadIcon } from './Icons';
import { SafeImg } from './SafeImg';
import './CoverLightbox.css';

export type CoverLightboxTarget = {
  src: string;
  title?: string;
  subtitle?: string;
};

type Listener = (target: CoverLightboxTarget | null) => void;
const listeners = new Set<Listener>();

export function openCoverLightbox(target: CoverLightboxTarget) {
  for (const fn of listeners) fn(target);
}

export function closeCoverLightbox() {
  for (const fn of listeners) fn(null);
}

export async function copyCoverImage(src: string): Promise<boolean> {
  if (typeof navigator === 'undefined' || !navigator.clipboard?.write) return false;
  try {
    const img = new Image();
    img.crossOrigin = 'anonymous';
    await new Promise<void>((resolve, reject) => {
      img.onload = () => resolve();
      img.onerror = () => reject(new Error('load failed'));
      img.src = src;
    });
    const canvas = document.createElement('canvas');
    canvas.width = img.naturalWidth || 500;
    canvas.height = img.naturalHeight || 500;
    const ctx = canvas.getContext('2d');
    if (!ctx) return false;
    ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
    const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, 'image/png'));
    if (!blob) return false;
    await navigator.clipboard.write([new ClipboardItem({ 'image/png': blob })]);
    return true;
  } catch {
    return false;
  }
}

export const CoverLightboxHost = memo(function CoverLightboxHost() {
  const t = useT();
  const [target, setTarget] = useState<CoverLightboxTarget | null>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    const handler: Listener = (next) => {
      setCopied(false);
      setTarget(next);
    };
    listeners.add(handler);
    return () => {
      listeners.delete(handler);
    };
  }, []);

  useEffect(() => {
    if (!target) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        e.stopPropagation();
        setTarget(null);
      }
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [target]);

  const onCopy = useCallback(() => {
    if (!target) return;
    void copyCoverImage(target.src).then((ok) => {
      if (!ok) return;
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    });
  }, [target]);

  const onDownload = useCallback(() => {
    if (!target) return;
    const a = document.createElement('a');
    a.href = target.src;
    a.download = `${(target.title || 'cover').replace(/[^\w\-. ]+/g, '_')}.jpg`;
    a.click();
  }, [target]);

  if (!target) return null;

  return createPortal(
    <div
      className="ui-clb"
      data-ui="cover-lightbox"
      role="dialog"
      aria-modal="true"
      aria-label={target.title || t('coverViewFull')}
      onClick={(e) => {
        if (e.target === e.currentTarget) setTarget(null);
      }}
    >
      <div className="ui-clb__card">
        <div className="ui-clb__media">
          <SafeImg src={target.src} alt={target.title ?? ''} className="ui-clb__img" />
        </div>
        <div className="ui-clb__bar">
          <div className="ui-clb__meta">
            {target.title && <span className="ui-clb__title">{target.title}</span>}
            {target.subtitle && <span className="ui-clb__sub">{target.subtitle}</span>}
          </div>
          <div className="ui-clb__acts">
            <button type="button" className="ui-clb__btn" onClick={onCopy}>
              {copied ? <CheckIcon size={14} /> : <CopyIcon size={14} />}
              <span>{copied ? t('copied') : t('coverCopyImage')}</span>
            </button>
            <button type="button" className="ui-clb__btn" onClick={onDownload}>
              <DownloadIcon size={14} />
              <span>{t('trDownload')}</span>
            </button>
            <button
              type="button"
              className="ui-clb__close"
              aria-label={t('close')}
              onClick={() => setTarget(null)}
            >
              <CloseIcon size={14} />
            </button>
          </div>
        </div>
      </div>
    </div>,
    document.getElementById('portal-root') ?? document.body,
  );
});
