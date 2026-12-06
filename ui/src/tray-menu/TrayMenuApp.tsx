import { type KeyboardEvent, useEffect, useRef, useState } from 'react';
import { isPageVisible, rpc, subscribeVisibility } from '../core';
import { ProfileScope } from '../core/profile';
import { useThemeLook } from '../ui';
import { MenuActions } from './MenuActions';
import { MenuActivity } from './MenuActivity';
import { MenuHeader } from './MenuHeader';
import { MenuNowPlaying } from './MenuNowPlaying';
import { MenuQuality } from './MenuQuality';
import { MenuStar } from './MenuStar';

export function TrayMenuApp() {
  useThemeLook();
  const rootRef = useRef<HTMLDivElement | null>(null);
  const lastHeightRef = useRef(0);
  const [appInfo, setAppInfo] = useState<{ version: string; os: string }>({
    version: '',
    os: 'macos',
  });

  useEffect(() => {
    let alive = true;
    void rpc('app.info')
      .then((info) => {
        if (alive) setAppInfo({ version: info.version, os: info.os });
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, []);

  useEffect(() => {
    const el = rootRef.current;
    if (!el) return;
    const report = () => {
      if (!isPageVisible()) return;
      const next = Math.ceil(el.getBoundingClientRect().height);
      if (next > 0 && next !== lastHeightRef.current) {
        lastHeightRef.current = next;
        void rpc('tray.resize_menu', { height: next }).catch(() => {});
      }
    };
    report();
    const observer = new ResizeObserver(report);
    observer.observe(el);
    const stopVisibility = subscribeVisibility((visible) => {
      if (visible) report();
    });
    return () => {
      stopVisibility();
      observer.disconnect();
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (event: globalThis.KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        void rpc('tray.hide_menu').catch(() => {});
        return;
      }
      if (
        event.key === ' ' &&
        !(event.target instanceof HTMLButtonElement) &&
        !(event.target instanceof HTMLInputElement)
      ) {
        event.preventDefault();
        void rpc('player.toggle').catch(() => {});
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
    };
  }, []);

  const onMenuKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
    const items = Array.from(
      event.currentTarget.querySelectorAll<HTMLElement>('[data-menu-focus="1"]:not(:disabled)'),
    );
    if (items.length === 0) return;
    event.preventDefault();
    const active = document.activeElement as HTMLElement | null;
    const idx = active ? items.indexOf(active) : -1;
    const step = event.key === 'ArrowDown' ? 1 : -1;
    const next =
      idx === -1 ? (step > 0 ? 0 : items.length - 1) : (idx + step + items.length) % items.length;
    items[next]?.focus();
  };

  return (
    <div
      ref={rootRef}
      className="tm-shell"
      data-ui="tray-menu"
      data-os={appInfo.os}
      role="menu"
      tabIndex={-1}
      onKeyDown={onMenuKeyDown}
    >
      <ProfileScope id="menu-header">
        <MenuHeader appVersion={appInfo.version} />
      </ProfileScope>
      <ProfileScope id="menu-now-playing">
        <MenuNowPlaying />
      </ProfileScope>
      <ProfileScope id="menu-activity">
        <MenuActivity />
      </ProfileScope>
      <ProfileScope id="menu-star">
        <MenuStar />
      </ProfileScope>
      <ProfileScope id="menu-quality">
        <MenuQuality />
      </ProfileScope>
      <ProfileScope id="menu-actions">
        <MenuActions />
      </ProfileScope>
    </div>
  );
}
