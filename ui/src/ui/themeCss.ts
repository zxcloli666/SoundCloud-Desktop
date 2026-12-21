import { useEffect } from 'react';
import { rpc, useSlice } from '../core';
import type { ElementSample, ProbeRoot } from '../core/gen/rpc';
import { loadBundledFont } from './fonts';

const PROBE_HOOKS: Record<ProbeRoot, readonly string[]> = {
  main: ['app', 'main', 'player', 'sidebar'],
};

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

function sampleHooks(root: ProbeRoot): ElementSample[] {
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  return PROBE_HOOKS[root].map((name) => {
    const el = document.querySelector(`[data-ui="${name}"]`) as HTMLElement | null;
    if (!el) {
      return {
        name,
        display_none: true,
        visibility_visible: false,
        opacity: 0,
        pointer_events_none: true,
        visible_width: 0,
        visible_height: 0,
      };
    }
    const style = window.getComputedStyle(el);
    const rect = el.getBoundingClientRect();
    const x0 = Math.max(0, rect.left);
    const y0 = Math.max(0, rect.top);
    const x1 = Math.min(vw, rect.right);
    const y1 = Math.min(vh, rect.bottom);
    const visible_width = Math.max(0, x1 - x0);
    const visible_height = Math.max(0, y1 - y0);
    const cx = x0 + visible_width / 2;
    const cy = y0 + visible_height / 2;
    const hit = visible_width > 0 && visible_height > 0 ? document.elementFromPoint(cx, cy) : null;
    return {
      name,
      display_none: style.display === 'none',
      visibility_visible: style.visibility === 'visible',
      opacity: Number.parseFloat(style.opacity) || 0,
      pointer_events_none: style.pointerEvents === 'none',
      visible_width,
      visible_height,
      hit_inside: hit ? el === hit || el.contains(hit) : false,
    };
  });
}

export function useThemeCss(root: ProbeRoot) {
  const activeCss = useSlice('themes.active', (a) => a?.css ?? '');
  const verifying = useSlice('themes.active', (a) => a?.verifying ?? false);
  const activeHash = useSlice('themes.active', (a) => a?.hash ?? null);
  const customCss = useSlice('themes.custom_css', (c) => c?.css ?? '');
  const activeFont = useSlice('themes.font', (f) => f?.font ?? null);
  const customFontName = useSlice('themes.font', (f) => f?.custom_name ?? '');
  const customFontUrl = useSlice('themes.font', (f) => f?.custom_url ?? null);

  useEffect(() => {
    if (activeFont) void loadBundledFont(activeFont);
  }, [activeFont]);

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
    if (!verifying || !activeCss || !activeHash) return;
    let cancelled = false;
    let raf2 = 0;
    const raf1 = requestAnimationFrame(() => {
      raf2 = requestAnimationFrame(() => {
        if (cancelled) return;
        const themed = sampleHooks(root);
        const themeEl = document.getElementById('sc-theme-css') as HTMLStyleElement | null;
        if (themeEl) themeEl.disabled = true;
        const baseline = sampleHooks(root);
        if (themeEl) themeEl.disabled = false;
        void rpc('themes.probe', { root, themed, baseline }).catch(() => {});
      });
    });
    return () => {
      cancelled = true;
      cancelAnimationFrame(raf1);
      if (raf2) cancelAnimationFrame(raf2);
    };
  }, [root, verifying, activeCss, activeHash]);
}
