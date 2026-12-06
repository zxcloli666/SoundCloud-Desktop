import { useCallback } from 'react';
import { useSlice } from '../core';
import type { Language } from '../core/gen/rpc';
import { collectionEn } from './locales/collection/en';
import { collectionEs } from './locales/collection/es';
import { collectionFr } from './locales/collection/fr';
import { collectionKo } from './locales/collection/ko';
import { collectionPt } from './locales/collection/pt';
import { collectionRu } from './locales/collection/ru';
import { collectionTr } from './locales/collection/tr';
import { en as baseEn } from './locales/en';
import { es as baseEs } from './locales/es';
import { fr as baseFr } from './locales/fr';
import { ko as baseKo } from './locales/ko';
import { libraryEn } from './locales/library/en';
import { libraryEs } from './locales/library/es';
import { libraryFr } from './locales/library/fr';
import { libraryKo } from './locales/library/ko';
import { libraryPt } from './locales/library/pt';
import { libraryRu } from './locales/library/ru';
import { libraryTr } from './locales/library/tr';
import { pt as basePt } from './locales/pt';
import { ru as baseRu } from './locales/ru';
import { searchEn } from './locales/search/en';
import { searchEs } from './locales/search/es';
import { searchFr } from './locales/search/fr';
import { searchKo } from './locales/search/ko';
import { searchPt } from './locales/search/pt';
import { searchRu } from './locales/search/ru';
import { searchTr } from './locales/search/tr';
import { tr as baseTr } from './locales/tr';
import { trackEn } from './locales/track/en';
import { trackEs } from './locales/track/es';
import { trackFr } from './locales/track/fr';
import { trackKo } from './locales/track/ko';
import { trackPt } from './locales/track/pt';
import { trackRu } from './locales/track/ru';
import { trackTr } from './locales/track/tr';

const en = { ...baseEn, ...libraryEn, ...searchEn, ...collectionEn, ...trackEn };
export type MessageKey = keyof typeof en;
export type Messages = Record<MessageKey, string>;

const LOCALES: Record<Language, Messages> = {
  en,
  ru: { ...baseRu, ...libraryRu, ...searchRu, ...collectionRu, ...trackRu },
  tr: { ...baseTr, ...libraryTr, ...searchTr, ...collectionTr, ...trackTr },
  ko: { ...baseKo, ...libraryKo, ...searchKo, ...collectionKo, ...trackKo },
  pt: { ...basePt, ...libraryPt, ...searchPt, ...collectionPt, ...trackPt },
  es: { ...baseEs, ...libraryEs, ...searchEs, ...collectionEs, ...trackEs },
  fr: { ...baseFr, ...libraryFr, ...searchFr, ...collectionFr, ...trackFr },
};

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
