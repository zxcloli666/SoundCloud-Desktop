import { starGiftBoxEn } from './en';
import type { starGiftBoxRu } from './ru';

export const starGiftBoxTr: Record<keyof typeof starGiftBoxRu, string> = {
  ...starGiftBoxEn,
  gbBannerBtn: 'STAR BOX oluştur',
  gbTabBuild: 'STAR BOX oluştur',
  gbTabMine: 'Hediyelerim',
  gbTabOpen: 'Hediye aç',
  gbTabHer: 'Onun için (K)',
  gbTabHim: 'Onun için (E)',
  gbTabWinter: 'Kış',
  gbTabLegendary: 'Efsanevi',
  gbTabAll: 'Tümü',
  gbCopyLink: 'Bağlantıyı kopyala',
  gbOpenNow: 'Hediyeyi aç',
  gbClaimBtn: 'Hediyeyi al',
  gbEquipNow: 'Etiketi tak',
};
