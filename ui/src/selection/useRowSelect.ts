import type { MouseEvent } from 'react';
import { rpc, useSlice } from '../core';
import type { SelectionBarView, SelectionMode } from '../core/gen/rpc';
import * as store from '../core/store';

export type SelectionKey = `ui_selection:${string}`;

export function useRowSelect(
  selectionKey: SelectionKey | null | undefined,
  urn: string,
  disabled = false,
) {
  const picked = useSlice(selectionKey ?? 'ui_selection:global', (s) =>
    Boolean(selectionKey && !disabled && s?.picked[urn]),
  );

  const onClickCapture = (event: MouseEvent) => {
    if (!selectionKey || disabled) return;
    let mode: SelectionMode | null = null;
    if (event.shiftKey) mode = 'range';
    else if (event.metaKey || event.ctrlKey) mode = 'toggle';
    else if (((store.get('ui.selection') as SelectionBarView | undefined)?.count ?? 0) > 0) {
      mode = 'click';
    }
    if (!mode) return;
    event.preventDefault();
    event.stopPropagation();
    void rpc('ui.selection_click', { key: selectionKey, urn, mode }).catch(() => {});
  };

  return {
    picked,
    'data-picked': picked ? 'true' : undefined,
    onClickCapture: selectionKey && !disabled ? onClickCapture : undefined,
  };
}
