import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import { useThemeCss, useThemeLook } from '../ui';

export const ThemeRuntime = memo(function ThemeRuntime() {
  useThemeLook();
  useThemeCss('main');

  const uiScale = useSlice('settings.desktop', (s) => s?.uiScale ?? 100);

  useEffect(() => {
    const nativeZoom = new URLSearchParams(window.location.search).get('surface') === 'main';
    if (nativeZoom) {
      document.documentElement.style.zoom = '';
      return;
    }
    const raw = uiScale || 100;
    const pct = raw <= 4 ? raw * 100 : raw;
    const clamped = Math.max(75, Math.min(150, pct));
    document.documentElement.style.zoom = clamped === 100 ? '' : String(clamped / 100);
  }, [uiScale]);

  useEffect(() => {
    const media = window.matchMedia('(prefers-color-scheme: light)');
    const sync = () => {
      void rpc('themes.set_system_scheme', {
        scheme: media.matches ? 'white' : 'dark',
      }).catch(() => {});
    };
    sync();
    media.addEventListener('change', sync);
    return () => media.removeEventListener('change', sync);
  }, []);

  useEffect(() => {
    const report = () => {
      void rpc('window.report_dpr', { dpr: window.devicePixelRatio || 1 }).catch(() => {});
    };
    report();
    window.addEventListener('resize', report);
    return () => window.removeEventListener('resize', report);
  }, []);

  useEffect(() => {
    void rpc('themes.alive', { alive: true }).catch(() => {});
  }, []);

  return null;
});
