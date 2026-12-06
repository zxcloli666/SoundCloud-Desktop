import { type ReactNode, useEffect } from 'react';
import { createPortal } from 'react-dom';
import { CloseIcon } from './AppIcons';
import { IconButton } from './IconButton';
import './Modal.css';

export type ModalProps = {
  open: boolean;
  title?: ReactNode;
  subtitle?: ReactNode;
  closeLabel: string;
  onClose: () => void;
  footer?: ReactNode;
  width?: number;
  bare?: boolean;
  locked?: boolean;
  zIndex?: number;
  children: ReactNode;
};

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

export function Modal({
  open,
  title,
  subtitle,
  closeLabel,
  onClose,
  footer,
  width = 520,
  bare = false,
  locked = false,
  zIndex,
  children,
}: ModalProps) {
  useEffect(() => {
    if (!open) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        if (!locked) onClose();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [open, locked, onClose]);

  if (!open) return null;

  return createPortal(
    <div
      className="ui-modal-backdrop"
      style={zIndex !== undefined ? { zIndex } : undefined}
      onMouseDown={() => {
        if (!locked) onClose();
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        className="ui-modal-wrap"
        style={{ maxWidth: width }}
        onMouseDown={(event) => event.stopPropagation()}
      >
        <div className={bare ? 'ui-modal ui-modal--bare' : 'ui-modal'} data-ui="modal">
          {bare ? (
            children
          ) : (
            <>
              <div className="ui-modal__head">
                <div className="ui-modal__titles">
                  <h2 className="ui-modal__title">{title}</h2>
                  {subtitle && <p className="ui-modal__sub">{subtitle}</p>}
                </div>
                <IconButton
                  variant="ghost"
                  size="sm"
                  disabled={locked}
                  aria-label={closeLabel}
                  icon={<CloseIcon size={12} />}
                  onClick={onClose}
                />
              </div>
              <div className="ui-modal__body">{children}</div>
              {footer && <div className="ui-modal__foot">{footer}</div>}
            </>
          )}
        </div>
      </div>
    </div>,
    portalRoot(),
  );
}
