import { authKo } from '../locales/auth/ko';
import { chatBackdropKo } from '../locales/chat/backdrop/ko';
import { chatEmbedsKo } from '../locales/chat/embeds/ko';
import { chatExtraKo } from '../locales/chat/extra/ko';
import { chatMediaKo } from '../locales/chat/media/ko';
import { chatPublicKo } from '../locales/chat/public/ko';
import { chatRoomKo } from '../locales/chat/room/ko';
import { chatShellKo } from '../locales/chat/shell/ko';
import { chatStorageKo } from '../locales/chat/storage/ko';
import { chatThreadKo } from '../locales/chat/thread/ko';
import { collectionKo } from '../locales/collection/ko';
import { discoverKo } from '../locales/discover/ko';
import { importKo } from '../locales/import/ko';
import { ko as baseKo } from '../locales/ko';
import { libraryKo } from '../locales/library/ko';
import { lyricsKo } from '../locales/lyrics/ko';
import { offlineKo } from '../locales/offline/ko';
import { peopleKo } from '../locales/people/ko';
import { queueKo } from '../locales/queue/ko';
import { recapKo } from '../locales/recap/ko';
import { recognizeKo } from '../locales/recognize/ko';
import { searchKo } from '../locales/search/ko';
import { settingsAppearanceKo } from '../locales/settings/appearance/ko';
import { settingsCoreKo } from '../locales/settings/core/ko';
import { settingsExtraKo } from '../locales/settings/extra/ko';
import { settingsParityKo } from '../locales/settings/parity/ko';
import { soundKo } from '../locales/sound/ko';
import { starCoreKo } from '../locales/star/core/ko';
import { starGiftBoxKo } from '../locales/star/gift-box/ko';
import { starManageKo } from '../locales/star/manage/ko';
import { starPartnerKo } from '../locales/star/partner/ko';
import { starShopKo } from '../locales/star/shop/ko';
import { studioKo } from '../locales/studio/ko';
import { systemKo } from '../locales/system/ko';
import { togetherKo } from '../locales/together/ko';
import { trackKo } from '../locales/track/ko';
import { voiceKo } from '../locales/voice/ko';
import { voiceSettingsKo } from '../locales/voice/settings/ko';
import type { Messages } from './en';

const ko: Messages = {
  ...baseKo,
  ...authKo,
  ...systemKo,
  ...libraryKo,
  ...offlineKo,
  ...searchKo,
  ...collectionKo,
  ...trackKo,
  ...lyricsKo,
  ...discoverKo,
  ...peopleKo,
  ...soundKo,
  ...starCoreKo,
  ...starManageKo,
  ...starPartnerKo,
  ...starShopKo,
  ...starGiftBoxKo,
  ...settingsCoreKo,
  ...settingsExtraKo,
  ...settingsParityKo,
  ...settingsAppearanceKo,
  ...importKo,
  ...togetherKo,
  ...voiceKo,
  ...voiceSettingsKo,
  ...queueKo,
  ...chatShellKo,
  ...chatExtraKo,
  ...chatThreadKo,
  ...chatMediaKo,
  ...chatStorageKo,
  ...chatEmbedsKo,
  ...chatPublicKo,
  ...chatBackdropKo,
  ...chatRoomKo,
  ...recapKo,
  ...recognizeKo,
  ...studioKo,
};

export default ko;
