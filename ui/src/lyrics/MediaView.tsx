import { memo, type ReactNode, useEffect } from 'react';
import { createPortal } from 'react-dom';
import { useT } from '../i18n';
import { CloseIcon } from '../ui';
import './MediaView.css';

export const MediaView = memo(function MediaView({
  children,
  wide = false,
  title,
  subtitle,
  onClose,
}: {
  children: ReactNode;
  wide?: boolean;
  title: string;
  subtitle: string;
  onClose: () => void;
}) {
  const t = useT();

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.stopPropagation();
        onClose();
      }
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [onClose]);

  if (typeof document === 'undefined') return null;

  return createPortal(
    <div data-scheme="dark" className="ly-media">
      <div className="ly-media__backdrop" onClick={onClose} />
      <button
        type="button"
        className="ly-media__close"
        aria-label={t('close')}
        title={t('close')}
        onClick={onClose}
      >
        <CloseIcon size={16} />
      </button>
      <div
        className={wide ? 'ly-media__frame is-wide' : 'ly-media__frame'}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="ly-media__stage">{children}</div>
      </div>
      <div className="ly-media__caption-wrap">
        <div className="ly-media__caption">
          <p className="ly-media__title">{title}</p>
          {subtitle && <p className="ly-media__sub">{subtitle}</p>}
        </div>
      </div>
    </div>,
    document.getElementById('portal-root') ?? document.body,
  );
});
