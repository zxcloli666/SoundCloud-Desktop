import { useCallback, useEffect, useSyncExternalStore } from 'react';
import { useSlice } from '../core';
import type { Language } from '../core/gen/rpc';
import { isMobileUi, useMobileUi } from '../core/mobile';
import type { MessageKey, Messages } from './lang/en';
import { mobileText } from './mobileText';

export type { MessageKey, Messages } from './lang/en';

const LOADERS: Record<Language, () => Promise<{ default: Messages }>> = {
  en: () => import('./lang/en'),
  ru: () => import('./lang/ru'),
  tr: () => import('./lang/tr'),
  ko: () => import('./lang/ko'),
  pt: () => import('./lang/pt'),
  es: () => import('./lang/es'),
  fr: () => import('./lang/fr'),
  uk: () => import('./lang/uk'),
  de: () => import('./lang/de'),
  ar: () => import('./lang/ar'),
  zh: () => import('./lang/zh'),
};

const AR_PLURAL_RULES = new Intl.PluralRules('ar');

const loaded = new Map<Language, Messages>();
const inflight = new Map<Language, Promise<Messages>>();
const listeners = new Set<() => void>();
let version = 0;

function notify() {
  version += 1;
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function snapshot(): number {
  return version;
}

export function ensureLocale(lang: Language): Promise<Messages> {
  const existing = loaded.get(lang);
  if (existing) return Promise.resolve(existing);
  const pending = inflight.get(lang);
  if (pending) return pending;
  const loader = LOADERS[lang] ?? LOADERS.en;
  const promise = loader()
    .then((mod) => {
      loaded.set(lang, mod.default);
      inflight.delete(lang);
      notify();
      return mod.default;
    })
    .catch((err) => {
      inflight.delete(lang);
      throw err;
    });
  inflight.set(lang, promise);
  return promise;
}

export function translate(
  lang: Language,
  key: MessageKey,
  vars?: Record<string, string | number>,
): string {
  const table = loaded.get(lang) ?? loaded.get('en');
  const base = table?.[key] ?? loaded.get('en')?.[key] ?? String(key);
  const raw = isMobileUi() ? mobileText(lang, key, base) : base;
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

export function selectPluralKey(
  lang: Language,
  count: number,
  one: MessageKey,
  few: MessageKey,
  many: MessageKey,
): MessageKey {
  const abs = Math.abs(count);
  if (lang === 'ru' || lang === 'uk') {
    const mod100 = abs % 100;
    const mod10 = mod100 % 10;
    if (mod10 === 1 && mod100 !== 11) return one;
    if (mod10 >= 2 && mod10 <= 4 && (mod100 < 12 || mod100 > 14)) return few;
    return many;
  }
  if (lang === 'ar') {
    const rule = AR_PLURAL_RULES.select(abs);
    if (rule === 'one') return one;
    if (rule === 'few') return few;
    return many;
  }
  if (lang === 'zh') return many;
  return abs === 1 ? one : many;
}

export function useLang(): Language {
  return useSlice('settings.core', (s) => s?.language ?? 'en');
}

export function useT() {
  const lang = useLang();
  const mobile = useMobileUi();
  const ver = useSyncExternalStore(subscribe, snapshot, snapshot);
  useEffect(() => {
    if (!loaded.has(lang)) {
      void ensureLocale(lang).catch(() => {});
    }
  }, [lang]);
  return useCallback(
    (key: MessageKey, vars?: Record<string, string | number>) => {
      void ver;
      void mobile;
      return translate(lang, key, vars);
    },
    [lang, ver, mobile],
  );
}
