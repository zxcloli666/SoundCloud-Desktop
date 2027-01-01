import {
  type CSSProperties,
  memo,
  type RefObject,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
} from 'react';
import { useChatDockWidth, useViewportWidth } from '../chat/openChat';
import { rpc, useBackHandler, useMobileUi, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { MobileSheet } from '../ui';
import { QueueEmpty } from './QueueEmpty';
import { QueueHeader } from './QueueHeader';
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

function useQueueDock(open: boolean): boolean {
  const collapsed = useSlice('settings.desktop', (s) => s?.sidebar_collapsed ?? false);
  const pinned = useSlice('settings.desktop', (s) => s?.queue_panel_pinned ?? false);
  const chatDocked = useChatDockWidth();
  const vw = useViewportWidth();
  const sidebar = collapsed ? SIDEBAR_COLLAPSED : SIDEBAR_EXPANDED;
  const minPage = pinned ? 360 : PAGE_MIN_WIDTH;
  const beside = vw - sidebar - chatDocked - QUEUE_DOCK_WIDTH >= minPage;
  const dockWidth = open && beside ? QUEUE_DOCK_WIDTH : 0;
  const overlayWidth =
    Math.round(Math.min(QUEUE_OVERLAY_MAX, Math.max(QUEUE_OVERLAY_MIN, vw * 0.25))) +
    QUEUE_OVERLAY_GAP;
  const floatWidth = !open ? 0 : beside ? QUEUE_DOCK_WIDTH : overlayWidth;

  useLayoutEffect(() => {
    const root = document.documentElement.style;
    root.setProperty('--queue-dock', `${dockWidth}px`);
    root.setProperty('--queue-float', `${floatWidth}px`);
    return () => {
      root.setProperty('--queue-dock', '0px');
      root.setProperty('--queue-float', '0px');
    };
  }, [dockWidth, floatWidth]);

  return beside;
}

function rgbStr(rgb: [number, number, number] | undefined, fallback: string): string {
  if (!rgb) return fallback;
  return `rgb(${rgb[0]} ${rgb[1]} ${rgb[2]})`;
}

const QueueContent = memo(function QueueContent({
  scrollRef,
  sentinelRef,
  onClose,
  onTop,
}: {
  scrollRef: RefObject<HTMLDivElement | null>;
  sentinelRef: RefObject<HTMLDivElement | null>;
  onClose: () => void;
  onTop: () => void;
}) {
  const headState = useSlice('ui.queue_head', (h) => (h === undefined ? -1 : h.empty ? 1 : 0));
  const listReady = useSlice('ui.queue_list', (l) => l !== undefined);
  const ready = headState !== -1 && listReady;
  const empty = headState !== 0;

  return (
    <>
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
                  <div ref={sentinelRef} className="q-hero__sentinel" aria-hidden="true" />
                  <div className="q-list-pad">
                    <QueueList scrollRef={scrollRef} />
                  </div>
                </div>
              ))}
          </div>
        </div>
      </div>
    </>
  );
});

const QueueFrame = memo(function QueueFrame({ beside }: { beside: boolean }) {
  const t = useT();
  const panelRef = useRef<HTMLDivElement | null>(null);
  const scrollRef = useRef<HTMLDivElement | null>(null);
  const sentinelRef = useRef<HTMLDivElement | null>(null);
  const primary = useSlice('palette.current', (p) => p?.cover?.tint_primary);
  const secondary = useSlice('palette.current', (p) => p?.cover?.tint_secondary);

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
        <QueueContent
          scrollRef={scrollRef}
          sentinelRef={sentinelRef}
          onClose={onClose}
          onTop={onTop}
        />
      </aside>
    </>
  );
});

const QueueSheet = memo(function QueueSheet({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const t = useT();
  const scrollRef = useRef<HTMLDivElement | null>(null);
  const sentinelRef = useRef<HTMLDivElement | null>(null);
  const primary = useSlice('palette.current', (p) => p?.cover?.tint_primary);
  const secondary = useSlice('palette.current', (p) => p?.cover?.tint_secondary);

  const onTop = useCallback(() => {
    scrollRef.current?.scrollTo({ top: 0, behavior: 'smooth' });
  }, []);

  const panelStyle = {
    '--q-c1': rgbStr(primary, 'var(--color-accent)'),
    '--q-c2': rgbStr(secondary, 'var(--color-accent)'),
  } as CSSProperties;

  return (
    <MobileSheet
      open={open}
      onClose={onClose}
      panelClassName="q-panel"
      panelStyle={panelStyle}
      role="dialog"
      ariaLabel={t('queue')}
      dataUi="queue"
      tabIndex={-1}
      zIndex={150}
      expandedGap={20}
      dragSelector=".msheet__grab, [data-sheet-drag], .q-head"
    >
      <QueueContent
        scrollRef={scrollRef}
        sentinelRef={sentinelRef}
        onClose={onClose}
        onTop={onTop}
      />
    </MobileSheet>
  );
});

export const QueueDrawer = memo(function QueueDrawer() {
  const open = useSlice('ui.shell', (s) => s?.queue_open ?? false);
  const mobile = useMobileUi();
  const beside = useQueueDock(open);
  const onClose = useCallback(() => {
    void rpc('ui.set_queue_open', { open: false }).catch(() => {});
  }, []);
  useBackHandler(open && !mobile, onClose);
  if (mobile) return <QueueSheet open={open} onClose={onClose} />;
  if (!open) return null;
  return <QueueFrame beside={beside} />;
});
