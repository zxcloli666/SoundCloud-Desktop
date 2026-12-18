import { type CSSProperties, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { NickStyleView } from '../core/gen/rpc';
import './nick-fonts.css';

export interface PresetNickFont {
  id: string;
  label: string;
  family: string;
  tag: string;
}

export const PRESET_NICK_FONTS: ReadonlyArray<PresetNickFont> = [
  { id: 'unifraktur', label: 'Gothic', family: '"sc-nick-unifraktur", serif', tag: 'Готика' },
  {
    id: 'rubik-glitch',
    label: 'Glitch',
    family: '"sc-nick-rubik-glitch", sans-serif',
    tag: 'Глитч',
  },
  { id: 'rubik-wet', label: 'Wet Paint', family: '"sc-nick-rubik-wet", sans-serif', tag: 'Потёки' },
  { id: 'press-start', label: '8-Bit', family: '"sc-nick-press-start", monospace', tag: 'Пиксель' },
  { id: 'ruslan', label: 'Slavic', family: '"sc-nick-ruslan", serif', tag: 'Брутал' },
  { id: 'syne', label: 'Syne Heavy', family: '"sc-nick-syne", sans-serif', tag: 'Широкий' },
  { id: 'syncopate', label: 'Cyber', family: '"sc-nick-syncopate", sans-serif', tag: 'Кибер' },
  {
    id: 'space-grotesk',
    label: 'Techno',
    family: '"sc-nick-space-grotesk", sans-serif',
    tag: 'Техно',
  },
  { id: 'caveat', label: 'Marker', family: '"sc-nick-caveat", cursive', tag: 'Маркер' },
  { id: 'comforter', label: 'Brush', family: '"sc-nick-comforter", cursive', tag: 'Кисть' },
];

const pendingBatch = new Set<string>();
let batchTimer: number | null = null;
const loadedCustomFonts = new Map<string, Promise<string>>();

function queueFetch(id: string) {
  if (!id || pendingBatch.has(id)) return;
  pendingBatch.add(id);
  if (batchTimer !== null) return;
  batchTimer = window.setTimeout(() => {
    batchTimer = null;
    const urns = Array.from(pendingBatch).slice(0, 100);
    pendingBatch.clear();
    if (urns.length > 0) {
      void rpc('ui.nick_styles_fetch', { urns }).catch(() => {});
    }
  }, 60);
}

export function normalizeNickUserId(urn: string): string {
  const parts = urn.split(':');
  return (parts[parts.length - 1] ?? urn).trim();
}

export function presetFontFamily(id: string | null | undefined): string | undefined {
  if (!id) return undefined;
  return PRESET_NICK_FONTS.find((f) => f.id === id)?.family;
}

function loadCustomFontFace(fontId: string, fontUrl: string): Promise<string> {
  const existing = loadedCustomFonts.get(fontId);
  if (existing) return existing;
  const familyName = `sc-nick-custom-${fontId.replace(/[^a-zA-Z0-9_-]/g, '')}`;
  const promise = new FontFace(familyName, `url("${fontUrl}")`)
    .load()
    .then((face) => {
      document.fonts.add(face);
      return `"${familyName}", var(--font-sans)`;
    })
    .catch(() => '');
  loadedCustomFonts.set(fontId, promise);
  return promise;
}

export function useNickStyle(userId: string | null | undefined): NickStyleView | null {
  const id = userId ? normalizeNickUserId(userId) : '';
  const style = useSlice('ui.nick_styles', (v) => (id ? (v?.styles[id] ?? null) : null));
  const hasEntry = useSlice('ui.nick_styles', (v) => (id ? id in (v?.styles ?? {}) : true));

  useEffect(() => {
    if (id && !hasEntry) {
      queueFetch(id);
    }
  }, [id, hasEntry]);

  return style;
}

export function useNickCss(
  style: NickStyleView | null | undefined,
  opts?: { compact?: boolean },
): CSSProperties | undefined {
  const [customFamily, setCustomFamily] = useState<string | null>(null);

  useEffect(() => {
    if (style?.fontKind === 'custom' && style.fontId && style.fontUrl) {
      let active = true;
      void loadCustomFontFace(style.fontId, style.fontUrl).then((fam) => {
        if (active && fam) setCustomFamily(fam);
      });
      return () => {
        active = false;
      };
    }
    setCustomFamily(null);
    return undefined;
  }, [style?.fontKind, style?.fontId, style?.fontUrl]);

  if (!style) return undefined;

  const out: CSSProperties = {};
  let hasAny = false;

  if (style.fontKind === 'preset') {
    const fam = presetFontFamily(style.fontId);
    if (fam) {
      out.fontFamily = fam;
      hasAny = true;
    }
  } else if (style.fontKind === 'custom' && customFamily) {
    out.fontFamily = customFamily;
    hasAny = true;
  }

  if (style.gradientColors.length >= 2) {
    const colors = [...style.gradientColors];
    if (style.gradientSpeed > 0) {
      colors.push(style.gradientColors[0]!);
    }
    out.backgroundImage = `linear-gradient(${style.gradientAngle}deg, ${colors.join(', ')})`;
    out.backgroundSize = style.gradientSpeed > 0 ? '240% 240%' : '100% 100%';
    out.WebkitBackgroundClip = 'text';
    out.backgroundClip = 'text';
    out.WebkitTextFillColor = 'transparent';
    if (style.gradientSpeed > 0) {
      const secs = Math.max(1.5, 11 - style.gradientSpeed);
      out.animation = `sc-nick-shimmer ${secs}s ease infinite`;
    }
    hasAny = true;
  }

  if (style.glowColor && style.glowIntensity > 0) {
    const blur = opts?.compact
      ? style.glowIntensity === 2
        ? 8
        : 4
      : style.glowIntensity === 2
        ? 16
        : 8;
    out.filter = `drop-shadow(0 0 ${blur}px ${style.glowColor})`;
    hasAny = true;
  }

  return hasAny ? out : undefined;
}
