import { starGiftBoxEn } from './en';
import type { starGiftBoxRu } from './ru';

export const starGiftBoxDe: Record<keyof typeof starGiftBoxRu, string> = {
  ...starGiftBoxEn,
  gbBannerBtn: 'STAR BOX erstellen',
  gbTabBuild: 'STAR BOX erstellen',
  gbTabMine: 'Meine Geschenke',
  gbTabOpen: 'Geschenk öffnen',
  gbStepStar: '1. STAR-Abo',
  gbStepTag: '2. Profil-Tag',
  gbStepWrap: '3. Verpackung & Karte',
  gbNoStar: 'Ohne Abo',
  gbOnlyTag: 'Nur Tag',
  gbNoTag: 'Kein Tag',
  gbTabHer: 'Für sie',
  gbTabHim: 'Für ihn',
  gbTabWinter: 'Winter',
  gbTabLegendary: 'Legendär',
  gbTabAll: 'Alle Tags',
  gbTotal: 'Gesamt',
  gbPayAndSeal: 'Bezahlen & verpacken',
  gbCopyLink: 'Link kopieren',
  gbOpenNow: 'Geschenk öffnen',
  gbClaimBtn: 'Geschenk abholen',
  gbEquipNow: 'Tag jetzt anlegen',
};
