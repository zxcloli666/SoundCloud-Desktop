import { starGiftBoxEn } from './en';
import type { starGiftBoxRu } from './ru';

export const starGiftBoxKo: Record<keyof typeof starGiftBoxRu, string> = {
  ...starGiftBoxEn,
  gbBannerBtn: 'STAR BOX 만들기',
  gbTabBuild: 'STAR BOX 만들기',
  gbTabMine: '내 선물',
  gbTabOpen: '선물 열기',
  gbCopyLink: '링크 복사',
  gbOpenNow: '선물 열기',
  gbClaimBtn: '선물 받기',
  gbEquipNow: '태그 장착',
};
