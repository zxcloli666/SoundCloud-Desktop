import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import { useThemeCss, useThemeLook } from '../ui';

export const ThemeRuntime = memo(function ThemeRuntime() {
  useThemeLook();
  useThemeCss('main');

  const uiScale = useSlice('settings.desktop', (s) => s?.ui_scale);
  const defaultScale = useSlice('ui.appearance_meta', (m) => m?.ui_scale_default);

  useEffect(() => {
    const nativeZoom = new URLSearchParams(window.location.search).get('surface') === 'main';
    if (nativeZoom) {
      document.documentElement.style.zoom = '';
      return;
    }
    if (uiScale === undefined || defaultScale === undefined) return;
    document.documentElement.style.zoom =
      uiScale === defaultScale ? '' : String(uiScale / defaultScale);
  }, [uiScale, defaultScale]);

  useEffect(() => {
    const media = window.matchMedia('(prefers-color-scheme: light)');
    const sync = () => {
      void rpc('themes.set_system_scheme', {
        scheme: media.matches ? 'white' : 'dark',
      }).catch(() => {});
    };
    const reportDpr = () => {
      void rpc('window.report_dpr', { dpr: window.devicePixelRatio || 1 }).catch(() => {});
    };
    let raf2 = 0;
    let timer: ReturnType<typeof setTimeout> | null = null;
    const raf1 = requestAnimationFrame(() => {
      raf2 = requestAnimationFrame(() => {
        timer = setTimeout(() => {
          sync();
          reportDpr();
          void rpc('themes.alive', { alive: true }).catch(() => {});
        }, 50);
      });
    });
    media.addEventListener('change', sync);
    window.addEventListener('resize', reportDpr);
    return () => {
      cancelAnimationFrame(raf1);
      if (raf2 !== 0) cancelAnimationFrame(raf2);
      if (timer !== null) clearTimeout(timer);
      media.removeEventListener('change', sync);
      window.removeEventListener('resize', reportDpr);
    };
  }, []);

  return null;
});
