import { starGiftBoxEn } from './en';
import type { starGiftBoxRu } from './ru';

export const starGiftBoxAr: Record<keyof typeof starGiftBoxRu, string> = {
  ...starGiftBoxEn,
  gbBannerBtn: 'إنشاء STAR BOX',
  gbTabBuild: 'إنشاء STAR BOX',
  gbTabMine: 'هداياي',
  gbTabOpen: 'فتح هدية',
  gbCopyLink: 'نسخ الرابط',
  gbOpenNow: 'فتح الهدية',
  gbClaimBtn: 'استلام الهدية',
  gbEquipNow: 'تجهيز الوسم الآن',
};
