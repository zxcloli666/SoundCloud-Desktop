import {
  Fragment,
  memo,
  type ReactNode,
  type PointerEvent as ReactPointerEvent,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { createPortal } from 'react-dom';
import { rpc, useBackHandler, useMobileUi, useSlice } from '../core';
import type { ContextMenuItem, ContextMenuView, MenuIcon } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import {
  ArrowDownToLineIcon,
  ArrowUpToLineIcon,
  BanIcon,
  CopyIcon,
  DiscIcon,
  DislikeIcon,
  DownloadIcon,
  HardDriveIcon,
  HeartIcon,
  ImageIcon,
  imageProxyUrl,
  LinkIcon,
  ListChecksIcon,
  ListEndIcon,
  ListStartIcon,
  ListXIcon,
  MenuSeparator,
  MomentsIcon,
  MusicNoteIcon,
  PinIcon,
  PlayIcon,
  PlaylistAddIcon,
  SafeImg,
  SendIcon,
  StarIcon,
  TrashIcon,
  UserIcon,
} from '../ui';
import './TrackContextMenu.css';

const PAD = 8;

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

function renderIcon(icon: MenuIcon, active: boolean): ReactNode {
  switch (icon) {
    case 'play':
      return <PlayIcon size={14} />;
    case 'list_start':
      return <ListStartIcon size={14} />;
    case 'list_end':
      return <ListEndIcon size={14} />;
    case 'list_x':
      return <ListXIcon size={14} />;
    case 'list_checks':
      return <ListChecksIcon size={14} />;
    case 'heart':
      return <HeartIcon size={14} filled={active} />;
    case 'star':
      return <StarIcon size={14} filled={active} />;
    case 'playlist_add':
      return <PlaylistAddIcon size={14} />;
    case 'hard_drive':
      return <HardDriveIcon size={14} />;
    case 'download':
      return <DownloadIcon size={14} />;
    case 'image':
      return <ImageIcon size={14} />;
    case 'arrow_up':
      return <ArrowUpToLineIcon size={14} />;
    case 'arrow_down':
      return <ArrowDownToLineIcon size={14} />;
    case 'trash':
      return <TrashIcon size={14} />;
    case 'moments':
      return <MomentsIcon size={14} />;
    case 'disc':
      return <DiscIcon size={14} />;
    case 'user':
      return <UserIcon size={14} />;
    case 'link':
      return <LinkIcon size={14} />;
    case 'copy':
      return <CopyIcon size={14} />;
    case 'dislike':
      return <DislikeIcon size={14} />;
    case 'ban':
      return <BanIcon size={14} />;
    case 'pin':
      return <PinIcon size={14} />;
    case 'send':
      return <SendIcon size={14} />;
  }
}

function closeMenu() {
  void rpc('ui.menu_close').catch(() => {});
}

async function runItem(id: string) {
  try {
    const outcome = await rpc('ui.menu_run', { id });
    if (outcome.navigate) {
      navigate(outcome.navigate);
    }
    if (outcome.copy_text && outcome.copy_kind) {
      let ok = false;
      try {
        await navigator.clipboard.writeText(outcome.copy_text);
        ok = true;
      } catch {
        ok = false;
      }
      void rpc('ui.menu_copy_done', { kind: outcome.copy_kind, ok }).catch(() => {});
    }
  } catch {}
}

const ContextMenuRow = memo(function ContextMenuRow({ item }: { item: ContextMenuItem }) {
  const t = useT();
  const label = t(
    item.label_key as MessageKey,
    item.label_arg ? { name: item.label_arg } : undefined,
  );
  const cls = ['ui-menu__item', item.active && 'is-active', item.danger && 'is-danger']
    .filter(Boolean)
    .join(' ');

  return (
    <button
      type="button"
      role="menuitem"
      data-ui="menu-item"
      data-menu-id={item.id}
      data-active={item.active ? 'true' : undefined}
      disabled={item.disabled}
      className={cls}
      onClick={() => void runItem(item.id)}
    >
      <span className="ui-menu__icon">{renderIcon(item.icon, item.active)}</span>
      <span className="ui-menu__label">{label}</span>
    </button>
  );
});

const ContextMenuSurface = memo(function ContextMenuSurface({ menu }: { menu: ContextMenuView }) {
  const menuRef = useRef<HTMLDivElement | null>(null);
  const mobile = useMobileUi();
  const cover = imageProxyUrl(menu.header.cover_raw, 't200x200');
  const [sheetFull, setSheetFull] = useState(false);
  const [sheetDragY, setSheetDragY] = useState(0);
  const sheetRef = useRef<{
    pointerId: number;
    startY: number;
    startAt: number;
    active: boolean;
  } | null>(null);

  useBackHandler(mobile, closeMenu);

  const onHandleDown = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (event.pointerType === 'mouse' && event.button !== 0) return;
    event.stopPropagation();
    event.currentTarget.setPointerCapture?.(event.pointerId);
    sheetRef.current = {
      pointerId: event.pointerId,
      startY: event.clientY,
      startAt: performance.now(),
      active: false,
    };
  };
  const onHandleMove = (event: ReactPointerEvent<HTMLDivElement>) => {
    const drag = sheetRef.current;
    if (!drag || drag.pointerId !== event.pointerId) return;
    const dy = event.clientY - drag.startY;
    if (!drag.active && Math.abs(dy) < 4) return;
    drag.active = true;
    event.preventDefault();
    setSheetDragY(dy < 0 ? dy * 0.4 : dy);
  };
  const finishHandle = (event: ReactPointerEvent<HTMLDivElement>, cancelled = false) => {
    const drag = sheetRef.current;
    if (!drag || drag.pointerId !== event.pointerId) return;
    sheetRef.current = null;
    setSheetDragY(0);
    if (event.currentTarget.hasPointerCapture?.(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
    if (cancelled) return;
    const dy = event.clientY - drag.startY;
    const velocity = dy / Math.max(1, performance.now() - drag.startAt);
    if (dy > 56 || (dy > 24 && velocity > 0.35)) {
      closeMenu();
      return;
    }
    if (dy < -36) {
      setSheetFull(true);
      return;
    }
    if (sheetFull && dy > 34) setSheetFull(false);
  };

  useLayoutEffect(() => {
    if (mobile) return;
    const el = menuRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const mw = rect.width || 240;
    const mh = rect.height || 260;
    const vw = window.innerWidth;
    const vh = window.innerHeight;

    let left = menu.x;
    let top = menu.above ? menu.y - mh : menu.y;

    if (left + mw > vw - PAD) left = Math.max(PAD, menu.x - mw);
    if (left + mw > vw - PAD) left = Math.max(PAD, vw - mw - PAD);
    if (left < PAD) left = PAD;

    if (top + mh > vh - PAD) top = Math.max(PAD, menu.y - mh);
    if (top + mh > vh - PAD) top = Math.max(PAD, vh - mh - PAD);
    if (top < PAD) top = PAD;

    el.style.left = `${left}px`;
    el.style.top = `${top}px`;
    el.style.visibility = 'visible';
  }, [mobile, menu.x, menu.y, menu.above]);

  useEffect(() => {
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target as Node | null;
      if (target && menuRef.current?.contains(target)) return;
      closeMenu();
    };
    const onScroll = (event: Event) => {
      const target = event.target as Node | null;
      if (target && menuRef.current?.contains(target)) return;
      closeMenu();
    };
    const onKeyDown = (event: KeyboardEvent) => {
      const root = menuRef.current;
      if (!root) return;
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        closeMenu();
        return;
      }
      if (event.key === 'Tab') {
        closeMenu();
        return;
      }
      const items = Array.from(
        root.querySelectorAll<HTMLButtonElement>('[role="menuitem"]:not(:disabled)'),
      );
      if (items.length === 0) return;
      const idx = items.indexOf(document.activeElement as HTMLButtonElement);
      if (event.key === 'ArrowDown') {
        event.preventDefault();
        items[(idx + 1) % items.length]?.focus();
      } else if (event.key === 'ArrowUp') {
        event.preventDefault();
        items[(idx - 1 + items.length) % items.length]?.focus();
      } else if (event.key === 'Home') {
        event.preventDefault();
        items[0]?.focus();
      } else if (event.key === 'End') {
        event.preventDefault();
        items[items.length - 1]?.focus();
      }
    };
    window.addEventListener('pointerdown', onPointerDown, true);
    window.addEventListener('scroll', onScroll, true);
    window.addEventListener('keydown', onKeyDown, true);
    window.addEventListener('resize', closeMenu);
    window.addEventListener('blur', closeMenu);
    return () => {
      window.removeEventListener('pointerdown', onPointerDown, true);
      window.removeEventListener('scroll', onScroll, true);
      window.removeEventListener('keydown', onKeyDown, true);
      window.removeEventListener('resize', closeMenu);
      window.removeEventListener('blur', closeMenu);
    };
  }, []);

  const content = (
    <>
      <div className="tcm-head">
        <span className="tcm-head__art">
          <SafeImg src={cover} alt="" decoding="async" fallback={<MusicNoteIcon size={15} />} />
        </span>
        <span className="tcm-head__copy">
          <span className="tcm-head__title">{menu.header.title}</span>
          {menu.header.subtitle && <span className="tcm-head__sub">{menu.header.subtitle}</span>}
        </span>
      </div>
      <MenuSeparator />
      {menu.groups.map((group, idx) => (
        <Fragment key={group.id}>
          {idx > 0 && <MenuSeparator />}
          {group.items.map((item) => (
            <ContextMenuRow key={item.id} item={item} />
          ))}
        </Fragment>
      ))}
    </>
  );

  if (mobile) {
    return createPortal(
      <div data-ui="context-menu-sheet" className="tcm-sheet">
        <div className="tcm-sheet__scrim" aria-hidden="true" onClick={closeMenu} />
        <div
          ref={menuRef}
          role="menu"
          aria-label={menu.header.title}
          data-ui="context-menu"
          data-full={sheetFull ? 'true' : undefined}
          className={
            sheetFull
              ? 'ui-menu tcm-menu tcm-sheet__panel is-full'
              : 'ui-menu tcm-menu tcm-sheet__panel'
          }
          style={
            sheetDragY !== 0
              ? { transform: `translate3d(0, ${sheetDragY}px, 0)`, transition: 'none' }
              : undefined
          }
          onContextMenu={(e) => e.preventDefault()}
        >
          <div
            className="tcm-sheet__handle"
            aria-hidden="true"
            onPointerDown={onHandleDown}
            onPointerMove={onHandleMove}
            onPointerUp={(e) => finishHandle(e)}
            onPointerCancel={(e) => finishHandle(e, true)}
          >
            <div className="tcm-sheet__grab" />
          </div>
          {content}
        </div>
      </div>,
      portalRoot(),
    );
  }

  return createPortal(
    <div
      ref={menuRef}
      role="menu"
      aria-label={menu.header.title}
      data-ui="context-menu"
      className="ui-menu tcm-menu"
      style={{ left: '-9999px', top: '-9999px', visibility: 'hidden' }}
      onContextMenu={(e) => e.preventDefault()}
    >
      {content}
    </div>,
    portalRoot(),
  );
});

const TrackContextMenuInner = memo(function TrackContextMenuInner() {
  const menu = useSlice('ui.context_menu', (m) => m ?? null);
  if (!menu) return null;
  return <ContextMenuSurface key={menu.id} menu={menu} />;
});

export const TrackContextMenuHost = memo(function TrackContextMenuHost() {
  return (
    <ProfileScope id="track-context-menu">
      <TrackContextMenuInner />
    </ProfileScope>
  );
});
