import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import type { ElementSample } from '../core/gen/rpc';
import { useThemeLook } from '../ui';

const PROBE_HOOKS = ['app', 'main', 'player', 'sidebar'] as const;

function upsertStyle(id: string, css: string) {
  let el = document.getElementById(id) as HTMLStyleElement | null;
  if (!css) {
    el?.remove();
    return;
  }
  if (!el) {
    el = document.createElement('style');
    el.id = id;
    document.head.appendChild(el);
  }
  if (el.textContent !== css) el.textContent = css;
}

function sampleHooks(): ElementSample[] {
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  return PROBE_HOOKS.map((name) => {
    const el = document.querySelector(`[data-ui="${name}"]`) as HTMLElement | null;
    if (!el) {
      return {
        name,
        displayNone: true,
        visibilityVisible: false,
        opacity: 0,
        pointerEventsNone: true,
        visibleWidth: 0,
        visibleHeight: 0,
      };
    }
    const style = window.getComputedStyle(el);
    const rect = el.getBoundingClientRect();
    const x0 = Math.max(0, rect.left);
    const y0 = Math.max(0, rect.top);
    const x1 = Math.min(vw, rect.right);
    const y1 = Math.min(vh, rect.bottom);
    const visibleWidth = Math.max(0, x1 - x0);
    const visibleHeight = Math.max(0, y1 - y0);
    const cx = x0 + visibleWidth / 2;
    const cy = y0 + visibleHeight / 2;
    const hit = visibleWidth > 0 && visibleHeight > 0 ? document.elementFromPoint(cx, cy) : null;
    return {
      name,
      displayNone: style.display === 'none',
      visibilityVisible: style.visibility === 'visible',
      opacity: Number.parseFloat(style.opacity) || 0,
      pointerEventsNone: style.pointerEvents === 'none',
      visibleWidth,
      visibleHeight,
      hitInside: hit ? el === hit || el.contains(hit) : false,
    };
  });
}

export const ThemeRuntime = memo(function ThemeRuntime() {
  useThemeLook();

  const activeCss = useSlice('themes.active', (a) => a?.css ?? '');
  const verifying = useSlice('themes.active', (a) => a?.verifying ?? false);
  const activeHash = useSlice('themes.active', (a) => a?.hash ?? null);
  const customCss = useSlice('themes.custom_css', (c) => c?.css ?? '');
  const customFontName = useSlice('themes.font', (f) => f?.customName ?? '');
  const customFontUrl = useSlice('themes.font', (f) => f?.customUrl ?? null);
  const uiScale = useSlice('settings.desktop', (s) => s?.uiScale ?? 100);

  useEffect(() => {
    upsertStyle('sc-theme-css', activeCss);
    const customEl = document.getElementById('sc-custom-css');
    if (customEl) document.head.appendChild(customEl);
  }, [activeCss]);

  useEffect(() => {
    upsertStyle('sc-custom-css', customCss);
  }, [customCss]);

  useEffect(() => {
    const css =
      customFontName && customFontUrl
        ? `@font-face { font-family: ${JSON.stringify(customFontName)}; src: url(${JSON.stringify(customFontUrl)}); font-display: swap; }`
        : '';
    upsertStyle('sc-custom-font', css);
  }, [customFontName, customFontUrl]);

  useEffect(() => {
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

  useEffect(() => {
    if (!verifying || !activeCss || !activeHash) return;
    let cancelled = false;
    const raf1 = requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        if (cancelled) return;
        const themed = sampleHooks();
        const themeEl = document.getElementById('sc-theme-css') as HTMLStyleElement | null;
        if (themeEl) themeEl.disabled = true;
        const baseline = sampleHooks();
        if (themeEl) themeEl.disabled = false;
        void rpc('themes.probe', { root: 'main', themed, baseline }).catch(() => {});
      });
    });
    return () => {
      cancelled = true;
      cancelAnimationFrame(raf1);
    };
  }, [verifying, activeCss, activeHash]);

  return null;
});
