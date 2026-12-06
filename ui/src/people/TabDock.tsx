import { memo, type ReactNode, useCallback, useLayoutEffect, useRef } from 'react';
import { formatCount } from '../ui';
import './TabDock.css';

export type TabDescriptor<T extends string = string> = {
  id: T;
  label: string;
  count?: number | null;
  countNode?: ReactNode;
};

type TabDockProps<T extends string = string> = {
  tabs: ReadonlyArray<TabDescriptor<T>>;
  active: T;
  onChange: (id: T) => void;
};

function TabDockImpl<T extends string>({ tabs, active, onChange }: TabDockProps<T>) {
  const dockRef = useRef<HTMLDivElement | null>(null);
  const pillRef = useRef<HTMLSpanElement | null>(null);

  useLayoutEffect(() => {
    const dock = dockRef.current;
    const pill = pillRef.current;
    if (!dock || !pill) return;
    const btn = dock.querySelector<HTMLButtonElement>(`[data-tab="${active}"]`);
    if (!btn) {
      pill.style.opacity = '0';
      return;
    }
    const update = () => {
      const dr = dock.getBoundingClientRect();
      const br = btn.getBoundingClientRect();
      const x = Math.round(br.left - dr.left + dock.scrollLeft);
      const w = Math.round(br.width);
      pill.style.left = `${x}px`;
      pill.style.width = `${w}px`;
      pill.style.opacity = '1';
    };
    update();
    const ro = new ResizeObserver(update);
    ro.observe(dock);
    ro.observe(btn);
    return () => ro.disconnect();
  }, [active]);

  const onWheel = useCallback((e: React.WheelEvent<HTMLDivElement>) => {
    const dock = dockRef.current;
    if (!dock || dock.scrollWidth <= dock.clientWidth + 1) return;
    if (Math.abs(e.deltaX) > Math.abs(e.deltaY)) return;
    dock.scrollLeft += e.deltaY;
  }, []);

  if (tabs.length === 0) return null;

  return (
    <div className="pp-dock-wrap">
      <div className="pp-dock-shell">
        <div ref={dockRef} role="tablist" onWheel={onWheel} className="pp-dock">
          <span ref={pillRef} className="pp-dock__pill" style={{ opacity: 0 }} aria-hidden="true" />
          {tabs.map((tab) => {
            const isActive = tab.id === active;
            return (
              <button
                key={tab.id}
                type="button"
                role="tab"
                aria-selected={isActive}
                data-tab={tab.id}
                data-ui="tab"
                data-active={isActive ? 'true' : undefined}
                onClick={() => onChange(tab.id)}
                className="pp-dock__btn"
              >
                <span>{tab.label}</span>
                {tab.countNode ??
                  (tab.count != null && (
                    <span className="pp-dock__count">{formatCount(tab.count)}</span>
                  ))}
              </button>
            );
          })}
        </div>
      </div>
    </div>
  );
}

export const TabDock = memo(TabDockImpl) as typeof TabDockImpl;
