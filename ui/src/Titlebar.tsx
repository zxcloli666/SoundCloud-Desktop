import type { MouseEvent } from 'react';
import { rpc } from './core';

type WindowMethod =
  | 'window.minimize'
  | 'window.toggle_maximize'
  | 'window.close'
  | 'window.start_drag';

function fire(method: WindowMethod) {
  rpc(method).catch(() => {});
}

function startDrag(event: MouseEvent) {
  if (event.button === 0 && event.detail === 1) fire('window.start_drag');
}

export function Titlebar() {
  return (
    <header className="titlebar">
      <div
        className="titlebar-drag"
        data-ui="titlebar-drag"
        onMouseDown={startDrag}
        onDoubleClick={() => fire('window.toggle_maximize')}
      >
        SoundCloud Desktop
      </div>
      <button type="button" aria-label="Minimize" onClick={() => fire('window.minimize')}>
        &#8211;
      </button>
      <button type="button" aria-label="Maximize" onClick={() => fire('window.toggle_maximize')}>
        &#9633;
      </button>
      <button
        type="button"
        className="close"
        aria-label="Close"
        onClick={() => fire('window.close')}
      >
        &#10005;
      </button>
    </header>
  );
}
