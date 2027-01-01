import { authEn } from '../locales/auth/en';
import { chatBackdropEn } from '../locales/chat/backdrop/en';
import { chatEmbedsEn } from '../locales/chat/embeds/en';
import { chatExtraEn } from '../locales/chat/extra/en';
import { chatMediaEn } from '../locales/chat/media/en';
import { chatPublicEn } from '../locales/chat/public/en';
import { chatRoomEn } from '../locales/chat/room/en';
import { chatShellEn } from '../locales/chat/shell/en';
import { chatStorageEn } from '../locales/chat/storage/en';
import { chatThreadEn } from '../locales/chat/thread/en';
import { collectionEn } from '../locales/collection/en';
import { discoverEn } from '../locales/discover/en';
import { en as baseEn } from '../locales/en';
import { importEn } from '../locales/import/en';
import { libraryEn } from '../locales/library/en';
import { lyricsEn } from '../locales/lyrics/en';
import { offlineEn } from '../locales/offline/en';
import { peopleEn } from '../locales/people/en';
import { queueEn } from '../locales/queue/en';
import { recapEn } from '../locales/recap/en';
import { recognizeEn } from '../locales/recognize/en';
import { searchEn } from '../locales/search/en';
import { settingsAppearanceEn } from '../locales/settings/appearance/en';
import { settingsCoreEn } from '../locales/settings/core/en';
import { settingsExtraEn } from '../locales/settings/extra/en';
import { settingsParityEn } from '../locales/settings/parity/en';
import { soundEn } from '../locales/sound/en';
import { starCoreEn } from '../locales/star/core/en';
import { starGiftBoxEn } from '../locales/star/gift-box/en';
import { starManageEn } from '../locales/star/manage/en';
import { starPartnerEn } from '../locales/star/partner/en';
import { starShopEn } from '../locales/star/shop/en';
import { studioEn } from '../locales/studio/en';
import { systemEn } from '../locales/system/en';
import { togetherEn } from '../locales/together/en';
import { trackEn } from '../locales/track/en';
import { voiceEn } from '../locales/voice/en';
import { voiceSettingsEn } from '../locales/voice/settings/en';

export const en = {
  ...baseEn,
  ...authEn,
  ...systemEn,
  ...libraryEn,
  ...offlineEn,
  ...searchEn,
  ...collectionEn,
  ...trackEn,
  ...lyricsEn,
  ...discoverEn,
  ...peopleEn,
  ...soundEn,
  ...starCoreEn,
  ...starManageEn,
  ...starPartnerEn,
  ...starShopEn,
  ...starGiftBoxEn,
  ...settingsCoreEn,
  ...settingsExtraEn,
  ...settingsParityEn,
  ...settingsAppearanceEn,
  ...importEn,
  ...togetherEn,
  ...voiceEn,
  ...voiceSettingsEn,
  ...queueEn,
  ...chatShellEn,
  ...chatExtraEn,
  ...chatThreadEn,
  ...chatMediaEn,
  ...chatStorageEn,
  ...chatEmbedsEn,
  ...chatPublicEn,
  ...chatBackdropEn,
  ...chatRoomEn,
  ...recapEn,
  ...recognizeEn,
  ...studioEn,
};

export type MessageKey = keyof typeof en;
export type Messages = Record<MessageKey, string>;

export default en;
