import {
  type CSSProperties,
  type ReactNode,
  type RefObject,
  useEffect,
  useLayoutEffect,
  useRef,
} from 'react';
import { createPortal } from 'react-dom';
import './Menu.css';

export type MenuAlign = 'start' | 'end' | 'center';
export type MenuSide = 'bottom' | 'top' | 'right';

export type MenuProps = {
  open: boolean;
  anchorRef?: RefObject<HTMLElement | null>;
  point?: { x: number; y: number } | null;
  side?: MenuSide;
  align?: MenuAlign;
  offset?: number;
  width?: number;
  ariaLabel?: string;
  onClose: () => void;
  children: ReactNode;
  className?: string;
};

export type MenuItemProps = {
  icon?: ReactNode;
  label: ReactNode;
  right?: ReactNode;
  active?: boolean;
  danger?: boolean;
  disabled?: boolean;
  onClick: () => void;
};

const PAD = 8;

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

function MenuPortal({
  anchorRef,
  point,
  side = 'bottom',
  align = 'start',
  offset = 6,
  width,
  ariaLabel,
  onClose,
  children,
  className,
}: Omit<MenuProps, 'open'>) {
  const menuRef = useRef<HTMLDivElement | null>(null);
  const posRef = useRef<{ left: number; top: number } | null>(null);

  useLayoutEffect(() => {
    const el = menuRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const mw = rect.width || width || 220;
    const mh = rect.height || 180;
    const vw = window.innerWidth;
    const vh = window.innerHeight;

    let left = PAD;
    let top = PAD;

    if (point) {
      left = point.x;
      top = point.y;
    } else if (anchorRef?.current) {
      const a = anchorRef.current.getBoundingClientRect();
      if (side === 'right') {
        left = a.right + offset;
        top = align === 'end' ? a.bottom - mh : a.top;
      } else {
        if (align === 'end') left = a.right - mw;
        else if (align === 'center') left = a.left + (a.width - mw) / 2;
        else left = a.left;
        top = side === 'top' ? a.top - mh - offset : a.bottom + offset;
      }
    }

    if (left + mw > vw - PAD) left = Math.max(PAD, vw - mw - PAD);
    if (left < PAD) left = PAD;
    if (top + mh > vh - PAD) top = Math.max(PAD, vh - mh - PAD);
    if (top < PAD) top = PAD;
    posRef.current = { left, top };
    el.style.left = `${left}px`;
    el.style.top = `${top}px`;
    el.style.visibility = 'visible';
  }, [anchorRef, point, side, align, offset, width]);

  useEffect(() => {
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target as Node | null;
      if (!target) return;
      if (menuRef.current?.contains(target)) return;
      if (anchorRef?.current?.contains(target)) return;
      onClose();
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        onClose();
      }
    };
    window.addEventListener('pointerdown', onPointerDown, true);
    window.addEventListener('keydown', onKeyDown, true);
    window.addEventListener('resize', onClose);
    return () => {
      window.removeEventListener('pointerdown', onPointerDown, true);
      window.removeEventListener('keydown', onKeyDown, true);
      window.removeEventListener('resize', onClose);
    };
  }, [anchorRef, onClose]);

  const pos = posRef.current;
  const style: CSSProperties = {
    left: pos ? `${pos.left}px` : '-9999px',
    top: pos ? `${pos.top}px` : '-9999px',
    width: width ? `${width}px` : undefined,
    visibility: pos ? 'visible' : 'hidden',
  };

  return createPortal(
    <div
      ref={menuRef}
      role="menu"
      aria-label={ariaLabel}
      data-ui="context-menu"
      className={['ui-menu', className].filter(Boolean).join(' ')}
      style={style}
    >
      {children}
    </div>,
    portalRoot(),
  );
}

export function Menu({ open, ...rest }: MenuProps) {
  if (!open) return null;
  return <MenuPortal {...rest} />;
}

export function MenuItem({
  icon,
  label,
  right,
  active = false,
  danger = false,
  disabled = false,
  onClick,
}: MenuItemProps) {
  const classes = ['ui-menu__item', active && 'is-active', danger && 'is-danger']
    .filter(Boolean)
    .join(' ');
  return (
    <button
      type="button"
      role="menuitem"
      data-ui="menu-item"
      data-active={active ? 'true' : undefined}
      disabled={disabled}
      className={classes}
      onClick={onClick}
    >
      {icon && <span className="ui-menu__icon">{icon}</span>}
      <span className="ui-menu__label">{label}</span>
      {right && <span className="ui-menu__right">{right}</span>}
    </button>
  );
}

export function MenuSeparator() {
  return <div className="ui-menu__sep" role="separator" />;
}
