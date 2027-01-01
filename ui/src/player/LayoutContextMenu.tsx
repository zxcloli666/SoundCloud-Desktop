import { type MouseEvent, memo, type ReactNode, useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { getCapabilities, rpc, useSlice } from '../core';
import type { LayoutScope } from '../core/gen/rpc';
import { useT } from '../i18n';
import { layoutItemMeta } from '../settings/appearance/layoutItems';
import { CheckIcon, LockIcon, RotateCcwIcon } from '../ui';
import './LayoutContextMenu.css';

type Point = { x: number; y: number };

let anchorPoint: Point = { x: 16, y: 16 };

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

export function openLayoutContextMenu(scope: LayoutScope, event: MouseEvent) {
  event.preventDefault();
  event.stopPropagation();
  if (!getCapabilities().desktop_layout) return;
  if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
  anchorPoint = { x: event.clientX, y: event.clientY };
  void rpc('ui.layout_menu_open', { scope }).catch(() => {});
}

export function useLayoutContextMenu(scope: LayoutScope): {
  onContextMenu: (event: MouseEvent) => void;
  menu: ReactNode;
} {
  return {
    onContextMenu: (event) => openLayoutContextMenu(scope, event),
    menu: null,
  };
}

export const LayoutContextMenuHost = memo(function LayoutContextMenuHost() {
  const t = useT();
  const view = useSlice('ui.layout_menu', (v) => v);
  const ref = useRef<HTMLDivElement | null>(null);
  const open = Boolean(view?.open && view.scope);

  useEffect(() => {
    if (!open) return;
    const onDown = (e: globalThis.MouseEvent) => {
      if (ref.current?.contains(e.target as Node | null)) return;
      void rpc('ui.layout_menu_close').catch(() => {});
    };
    window.addEventListener('mousedown', onDown, true);
    return () => window.removeEventListener('mousedown', onDown, true);
  }, [open]);

  if (!open || !view?.scope) return null;

  const { scope, entries, pristine, reset_group: resetGroup, two_columns: twoColumns } = view;
  const width = twoColumns ? 432 : 244;
  const left = Math.max(10, Math.min(window.innerWidth - width - 10, anchorPoint.x));
  const estHeight = Math.min(
    window.innerHeight - 20,
    Math.ceil(entries.length / (twoColumns ? 2 : 1)) * 34 + 62,
  );
  const top = Math.max(10, Math.min(window.innerHeight - estHeight - 10, anchorPoint.y));

  return createPortal(
    <div
      ref={ref}
      role="menu"
      data-ui="context-menu"
      data-menu="layout"
      className={twoColumns ? 'lm-pop lm-pop--wide' : 'lm-pop'}
      style={{ left, top, width }}
      onContextMenu={(e) => e.preventDefault()}
    >
      <div className={twoColumns ? 'lm-grid lm-grid--2' : 'lm-grid'}>
        {entries.map((entry) => {
          const meta = layoutItemMeta(scope, entry.id);
          return (
            <button
              key={entry.id}
              type="button"
              role="menuitemcheckbox"
              data-ui="menu-item"
              aria-checked={!entry.hidden}
              disabled={entry.locked}
              title={entry.locked ? t('apLayoutAlwaysVisible') : undefined}
              className="lm-item"
              onClick={() =>
                void rpc('ui.appearance_layout_toggle', { scope, id: entry.id }).catch(() => {})
              }
            >
              <span className="lm-item__icon">{meta.icon}</span>
              <span className="lm-item__label">{t(meta.label)}</span>
              {entry.locked ? (
                <span className="lm-item__lock">
                  <LockIcon size={12} />
                </span>
              ) : (
                <span className={!entry.hidden ? 'lm-check is-on' : 'lm-check'}>
                  {!entry.hidden && <CheckIcon size={10} />}
                </span>
              )}
            </button>
          );
        })}
      </div>
      <div role="separator" className="lm-sep" />
      <button
        type="button"
        role="menuitem"
        data-ui="menu-item"
        disabled={pristine || !resetGroup}
        className="lm-item"
        onClick={() => {
          if (!resetGroup) return;
          void rpc('ui.appearance_layout_reset_group', { group: resetGroup }).catch(() => {});
        }}
      >
        <span className="lm-item__icon">
          <RotateCcwIcon size={13} />
        </span>
        <span className="lm-item__label">{t('apLayoutResetDefault')}</span>
      </button>
    </div>,
    portalRoot(),
  );
});
