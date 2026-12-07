import { useCallback } from 'react';
import { useSlice } from '../core';
import type { Language } from '../core/gen/rpc';
import { en, LOCALES, type MessageKey } from './bundles';

export type { MessageKey, Messages } from './bundles';

export function translate(
  lang: Language,
  key: MessageKey,
  vars?: Record<string, string | number>,
): string {
  const table = LOCALES[lang] ?? en;
  const raw = table[key] ?? en[key];
  if (!vars) return raw;
  return raw.replace(/\{(\w+)\}/g, (_, name: string) => String(vars[name] ?? ''));
}

export function formatShortDate(lang: Language, epochSec: number): string {
  try {
    return new Intl.DateTimeFormat(lang, { day: 'numeric', month: 'short' }).format(
      new Date(epochSec * 1000),
    );
  } catch {
    return new Date(epochSec * 1000).toLocaleDateString();
  }
}

export function useLang(): Language {
  return useSlice('settings.core', (s) => s?.language ?? 'en');
}

export function useT() {
  const lang = useLang();
  return useCallback(
    (key: MessageKey, vars?: Record<string, string | number>) => translate(lang, key, vars),
    [lang],
  );
}
