import { useCallback } from 'react';
import { useSlice } from '../core';
import type { Language } from '../core/gen/rpc';
import { authEn } from './locales/auth/en';
import { authEs } from './locales/auth/es';
import { authFr } from './locales/auth/fr';
import { authKo } from './locales/auth/ko';
import { authPt } from './locales/auth/pt';
import { authRu } from './locales/auth/ru';
import { authTr } from './locales/auth/tr';
import { collectionEn } from './locales/collection/en';
import { collectionEs } from './locales/collection/es';
import { collectionFr } from './locales/collection/fr';
import { collectionKo } from './locales/collection/ko';
import { collectionPt } from './locales/collection/pt';
import { collectionRu } from './locales/collection/ru';
import { collectionTr } from './locales/collection/tr';
import { discoverEn } from './locales/discover/en';
import { discoverEs } from './locales/discover/es';
import { discoverFr } from './locales/discover/fr';
import { discoverKo } from './locales/discover/ko';
import { discoverPt } from './locales/discover/pt';
import { discoverRu } from './locales/discover/ru';
import { discoverTr } from './locales/discover/tr';
import { en as baseEn } from './locales/en';
import { es as baseEs } from './locales/es';
import { fr as baseFr } from './locales/fr';
import { importEn } from './locales/import/en';
import { importEs } from './locales/import/es';
import { importFr } from './locales/import/fr';
import { importKo } from './locales/import/ko';
import { importPt } from './locales/import/pt';
import { importRu } from './locales/import/ru';
import { importTr } from './locales/import/tr';
import { ko as baseKo } from './locales/ko';
import { libraryEn } from './locales/library/en';
import { libraryEs } from './locales/library/es';
import { libraryFr } from './locales/library/fr';
import { libraryKo } from './locales/library/ko';
import { libraryPt } from './locales/library/pt';
import { libraryRu } from './locales/library/ru';
import { libraryTr } from './locales/library/tr';
import { offlineEn } from './locales/offline/en';
import { offlineEs } from './locales/offline/es';
import { offlineFr } from './locales/offline/fr';
import { offlineKo } from './locales/offline/ko';
import { offlinePt } from './locales/offline/pt';
import { offlineRu } from './locales/offline/ru';
import { offlineTr } from './locales/offline/tr';
import { peopleEn } from './locales/people/en';
import { peopleEs } from './locales/people/es';
import { peopleFr } from './locales/people/fr';
import { peopleKo } from './locales/people/ko';
import { peoplePt } from './locales/people/pt';
import { peopleRu } from './locales/people/ru';
import { peopleTr } from './locales/people/tr';
import { pt as basePt } from './locales/pt';
import { queueEn, queueEs, queueFr, queueKo, queuePt, queueRu, queueTr } from './locales/queue';
import { ru as baseRu } from './locales/ru';
import { searchEn } from './locales/search/en';
import { searchEs } from './locales/search/es';
import { searchFr } from './locales/search/fr';
import { searchKo } from './locales/search/ko';
import { searchPt } from './locales/search/pt';
import { searchRu } from './locales/search/ru';
import { searchTr } from './locales/search/tr';
import { settingsCoreEn } from './locales/settings/core/en';
import { settingsCoreEs } from './locales/settings/core/es';
import { settingsCoreFr } from './locales/settings/core/fr';
import { settingsCoreKo } from './locales/settings/core/ko';
import { settingsCorePt } from './locales/settings/core/pt';
import { settingsCoreRu } from './locales/settings/core/ru';
import { settingsCoreTr } from './locales/settings/core/tr';
import { settingsExtraEn } from './locales/settings/extra/en';
import { settingsExtraEs } from './locales/settings/extra/es';
import { settingsExtraFr } from './locales/settings/extra/fr';
import { settingsExtraKo } from './locales/settings/extra/ko';
import { settingsExtraPt } from './locales/settings/extra/pt';
import { settingsExtraRu } from './locales/settings/extra/ru';
import { settingsExtraTr } from './locales/settings/extra/tr';
import {
  settingsParityEn,
  settingsParityEs,
  settingsParityFr,
  settingsParityKo,
  settingsParityPt,
  settingsParityRu,
  settingsParityTr,
} from './locales/settings/parity';
import { soundEn } from './locales/sound/en';
import { soundEs } from './locales/sound/es';
import { soundFr } from './locales/sound/fr';
import { soundKo } from './locales/sound/ko';
import { soundPt } from './locales/sound/pt';
import { soundRu } from './locales/sound/ru';
import { soundTr } from './locales/sound/tr';
import { starEn, starEs, starFr, starKo, starPt, starRu, starTr } from './locales/star';
import { systemEn } from './locales/system/en';
import { systemEs } from './locales/system/es';
import { systemFr } from './locales/system/fr';
import { systemKo } from './locales/system/ko';
import { systemPt } from './locales/system/pt';
import { systemRu } from './locales/system/ru';
import { systemTr } from './locales/system/tr';
import { togetherEn } from './locales/together/en';
import { togetherEs } from './locales/together/es';
import { togetherFr } from './locales/together/fr';
import { togetherKo } from './locales/together/ko';
import { togetherPt } from './locales/together/pt';
import { togetherRu } from './locales/together/ru';
import { togetherTr } from './locales/together/tr';
import { tr as baseTr } from './locales/tr';
import { trackEn } from './locales/track/en';
import { trackEs } from './locales/track/es';
import { trackFr } from './locales/track/fr';
import { trackKo } from './locales/track/ko';
import { trackPt } from './locales/track/pt';
import { trackRu } from './locales/track/ru';
import { trackTr } from './locales/track/tr';
import { voiceEn, voiceEs, voiceFr, voiceKo, voicePt, voiceRu, voiceTr } from './locales/voice';

const en = {
  ...baseEn,
  ...authEn,
  ...systemEn,
  ...libraryEn,
  ...offlineEn,
  ...searchEn,
  ...collectionEn,
  ...trackEn,
  ...discoverEn,
  ...peopleEn,
  ...soundEn,
  ...starEn,
  ...settingsCoreEn,
  ...settingsExtraEn,
  ...settingsParityEn,
  ...importEn,
  ...togetherEn,
  ...voiceEn,
  ...queueEn,
};
export type MessageKey = keyof typeof en;
export type Messages = Record<MessageKey, string>;

const LOCALES: Record<Language, Messages> = {
  en,
  ru: {
    ...baseRu,
    ...authRu,
    ...systemRu,
    ...libraryRu,
    ...offlineRu,
    ...searchRu,
    ...collectionRu,
    ...trackRu,
    ...discoverRu,
    ...peopleRu,
    ...soundRu,
    ...starRu,
    ...settingsCoreRu,
    ...settingsExtraRu,
    ...settingsParityRu,
    ...importRu,
    ...togetherRu,
    ...voiceRu,
    ...queueRu,
  },
  tr: {
    ...baseTr,
    ...authTr,
    ...systemTr,
    ...libraryTr,
    ...offlineTr,
    ...searchTr,
    ...collectionTr,
    ...trackTr,
    ...discoverTr,
    ...peopleTr,
    ...soundTr,
    ...starTr,
    ...settingsCoreTr,
    ...settingsExtraTr,
    ...settingsParityTr,
    ...importTr,
    ...togetherTr,
    ...voiceTr,
    ...queueTr,
  },
  ko: {
    ...baseKo,
    ...authKo,
    ...systemKo,
    ...libraryKo,
    ...offlineKo,
    ...searchKo,
    ...collectionKo,
    ...trackKo,
    ...discoverKo,
    ...peopleKo,
    ...soundKo,
    ...starKo,
    ...settingsCoreKo,
    ...settingsExtraKo,
    ...settingsParityKo,
    ...importKo,
    ...togetherKo,
    ...voiceKo,
    ...queueKo,
  },
  pt: {
    ...basePt,
    ...authPt,
    ...systemPt,
    ...libraryPt,
    ...offlinePt,
    ...searchPt,
    ...collectionPt,
    ...trackPt,
    ...discoverPt,
    ...peoplePt,
    ...soundPt,
    ...starPt,
    ...settingsCorePt,
    ...settingsExtraPt,
    ...settingsParityPt,
    ...importPt,
    ...togetherPt,
    ...voicePt,
    ...queuePt,
  },
  es: {
    ...baseEs,
    ...authEs,
    ...systemEs,
    ...libraryEs,
    ...offlineEs,
    ...searchEs,
    ...collectionEs,
    ...trackEs,
    ...discoverEs,
    ...peopleEs,
    ...soundEs,
    ...starEs,
    ...settingsCoreEs,
    ...settingsExtraEs,
    ...settingsParityEs,
    ...importEs,
    ...togetherEs,
    ...voiceEs,
    ...queueEs,
  },
  fr: {
    ...baseFr,
    ...authFr,
    ...systemFr,
    ...libraryFr,
    ...offlineFr,
    ...searchFr,
    ...collectionFr,
    ...trackFr,
    ...discoverFr,
    ...peopleFr,
    ...soundFr,
    ...starFr,
    ...settingsCoreFr,
    ...settingsExtraFr,
    ...settingsParityFr,
    ...importFr,
    ...togetherFr,
    ...voiceFr,
    ...queueFr,
  },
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
