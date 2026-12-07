import { useCallback } from 'react';
import type { Language } from '../core/gen/rpc';
import { useLang } from '../i18n';

const UNITS = ['byte', 'kilobyte', 'megabyte', 'gigabyte'] as const;

export function formatBytes(bytes: number, lang: Language | string = 'en'): string {
  const safe = Math.max(0, Number.isFinite(bytes) ? bytes : 0);
  let value = safe;
  let idx = 0;
  while (value >= 1024 && idx < UNITS.length - 1) {
    value /= 1024;
    idx += 1;
  }
  const digits = idx === 0 ? 0 : value >= 100 ? 0 : value >= 10 ? 1 : 2;
  try {
    return new Intl.NumberFormat(lang, {
      style: 'unit',
      unit: UNITS[idx],
      unitDisplay: 'short',
      maximumFractionDigits: digits,
    }).format(value);
  } catch {
    const short = ['B', 'KB', 'MB', 'GB'][idx] ?? 'B';
    return `${value.toFixed(digits)} ${short}`;
  }
}

export function useFormatBytes(): (bytes: number) => string {
  const lang = useLang();
  return useCallback((bytes: number) => formatBytes(bytes, lang), [lang]);
}
