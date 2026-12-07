import {
  type CSSProperties,
  memo,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useSyncExternalStore,
} from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { QueueEmpty } from './QueueEmpty';
import { QueueHeader } from './QueueHeader';
import { QueueHero } from './QueueHero';
import { QueueList } from './QueueList';
import './QueueDrawer.css';
import './QueueHero.css';
import './QueueList.css';
import './QueueRow.css';

const QUEUE_DOCK_WIDTH = 380;
const QUEUE_OVERLAY_MIN = 360;
const QUEUE_OVERLAY_MAX = 420;
const QUEUE_OVERLAY_GAP = 8;
const PAGE_MIN_WIDTH = 600;
const SIDEBAR_EXPANDED = 228;
const SIDEBAR_COLLAPSED = 68;

function subscribeResize(onChange: () => void) {
  window.addEventListener('resize', onChange);
  return () => window.removeEventListener('resize', onChange);
}

function readViewportWidth(): number {
  return typeof window === 'undefined' ? 1280 : window.innerWidth;
}

function useQueueDock(open: boolean): boolean {
  const collapsed = useSlice('settings.desktop', (s) => s?.sidebarCollapsed ?? false);
  const vw = useSyncExternalStore(subscribeResize, readViewportWidth, () => 1280);
  const sidebar = collapsed ? SIDEBAR_COLLAPSED : SIDEBAR_EXPANDED;
  const beside = vw - sidebar - QUEUE_DOCK_WIDTH >= PAGE_MIN_WIDTH;
  const dockWidth = open && beside ? QUEUE_DOCK_WIDTH : 0;
  const overlayWidth =
    Math.round(Math.min(QUEUE_OVERLAY_MAX, Math.max(QUEUE_OVERLAY_MIN, vw * 0.25))) +
    QUEUE_OVERLAY_GAP;
  const floatWidth = !open ? 0 : beside ? QUEUE_DOCK_WIDTH : overlayWidth;

  useLayoutEffect(() => {
    const root = document.documentElement.style;
    root.setProperty('--right-dock', `${dockWidth}px`);
    root.setProperty('--right-float', `${floatWidth}px`);
    return () => {
      root.setProperty('--right-dock', '0px');
      root.setProperty('--right-float', '0px');
    };
  }, [dockWidth, floatWidth]);

  return beside;
}

function rgbStr(rgb: [number, number, number] | undefined, fallback: string): string {
  if (!rgb) return fallback;
  return `rgb(${rgb[0]} ${rgb[1]} ${rgb[2]})`;
}

const QueueFrame = memo(function QueueFrame({ beside }: { beside: boolean }) {
  const t = useT();
  const panelRef = useRef<HTMLDivElement | null>(null);
  const scrollRef = useRef<HTMLDivElement | null>(null);
  const sentinelRef = useRef<HTMLDivElement | null>(null);
  const headState = useSlice('ui.queue_head', (h) => (h === undefined ? -1 : h.empty ? 1 : 0));
  const listReady = useSlice('ui.queue_list', (l) => l !== undefined);
  const primary = useSlice('palette.current', (p) => p?.cover?.tintPrimary);
  const secondary = useSlice('palette.current', (p) => p?.cover?.tintSecondary);

  const ready = headState !== -1 && listReady;
  const empty = headState !== 0;

  const onClose = useCallback(() => {
    void rpc('ui.set_queue_open', { open: false }).catch(() => {});
  }, []);

  const onTop = useCallback(() => {
    scrollRef.current?.scrollTo({ top: 0, behavior: 'smooth' });
  }, []);

  useEffect(() => {
    if (!beside) panelRef.current?.focus({ preventScroll: true });
  }, [beside]);

  const panelStyle = {
    '--q-c1': rgbStr(primary, 'var(--color-accent)'),
    '--q-c2': rgbStr(secondary, 'var(--color-accent)'),
  } as CSSProperties;

  return (
    <>
      {!beside && <div className="q-scrim" data-state="open" onClick={onClose} />}
      <aside
        ref={panelRef}
        role={beside ? 'complementary' : 'dialog'}
        aria-label={t('queue')}
        tabIndex={-1}
        data-ui="queue"
        data-state="open"
        data-beside={beside ? 'true' : undefined}
        style={panelStyle}
        className="q-panel"
      >
        <div className="q-bg" />
        <div data-empty={empty ? 'true' : 'false'} className="q-wash" />
        <div className="q-content">
          {ready ? (
            <ProfileScope id="queue-header">
              <QueueHeader
                empty={empty}
                scrollRef={scrollRef}
                sentinelRef={sentinelRef}
                onClose={onClose}
                onTop={onTop}
              />
            </ProfileScope>
          ) : (
            <div className="q-head" aria-hidden="true" />
          )}
          <div className="q-body">
            <div ref={scrollRef} data-scroll-root="" className="q-scroll">
              {ready &&
                (empty ? (
                  <QueueEmpty />
                ) : (
                  <div className="q-inner">
                    <ProfileScope id="queue-hero">
                      <QueueHero sentinelRef={sentinelRef} />
                    </ProfileScope>
                    <div className="q-list-pad">
                      <QueueList scrollRef={scrollRef} />
                    </div>
                  </div>
                ))}
            </div>
          </div>
        </div>
      </aside>
    </>
  );
});

export const QueueDrawer = memo(function QueueDrawer() {
  const open = useSlice('ui.shell', (s) => s?.queueOpen ?? false);
  const beside = useQueueDock(open);
  if (!open) return null;
  return <QueueFrame beside={beside} />;
});
