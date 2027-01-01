import { authEs } from '../locales/auth/es';
import { chatBackdropEs } from '../locales/chat/backdrop/es';
import { chatEmbedsEs } from '../locales/chat/embeds/es';
import { chatExtraEs } from '../locales/chat/extra/es';
import { chatMediaEs } from '../locales/chat/media/es';
import { chatPublicEs } from '../locales/chat/public/es';
import { chatRoomEs } from '../locales/chat/room/es';
import { chatShellEs } from '../locales/chat/shell/es';
import { chatStorageEs } from '../locales/chat/storage/es';
import { chatThreadEs } from '../locales/chat/thread/es';
import { collectionEs } from '../locales/collection/es';
import { discoverEs } from '../locales/discover/es';
import { es as baseEs } from '../locales/es';
import { importEs } from '../locales/import/es';
import { libraryEs } from '../locales/library/es';
import { lyricsEs } from '../locales/lyrics/es';
import { offlineEs } from '../locales/offline/es';
import { peopleEs } from '../locales/people/es';
import { queueEs } from '../locales/queue/es';
import { recapEs } from '../locales/recap/es';
import { recognizeEs } from '../locales/recognize/es';
import { searchEs } from '../locales/search/es';
import { settingsAppearanceEs } from '../locales/settings/appearance/es';
import { settingsCoreEs } from '../locales/settings/core/es';
import { settingsExtraEs } from '../locales/settings/extra/es';
import { settingsParityEs } from '../locales/settings/parity/es';
import { soundEs } from '../locales/sound/es';
import { starCoreEs } from '../locales/star/core/es';
import { starGiftBoxEs } from '../locales/star/gift-box/es';
import { starManageEs } from '../locales/star/manage/es';
import { starPartnerEs } from '../locales/star/partner/es';
import { starShopEs } from '../locales/star/shop/es';
import { studioEs } from '../locales/studio/es';
import { systemEs } from '../locales/system/es';
import { togetherEs } from '../locales/together/es';
import { trackEs } from '../locales/track/es';
import { voiceEs } from '../locales/voice/es';
import { voiceSettingsEs } from '../locales/voice/settings/es';
import type { Messages } from './en';

const es: Messages = {
  ...baseEs,
  ...authEs,
  ...systemEs,
  ...libraryEs,
  ...offlineEs,
  ...searchEs,
  ...collectionEs,
  ...trackEs,
  ...lyricsEs,
  ...discoverEs,
  ...peopleEs,
  ...soundEs,
  ...starCoreEs,
  ...starManageEs,
  ...starPartnerEs,
  ...starShopEs,
  ...starGiftBoxEs,
  ...settingsCoreEs,
  ...settingsExtraEs,
  ...settingsParityEs,
  ...settingsAppearanceEs,
  ...importEs,
  ...togetherEs,
  ...voiceEs,
  ...voiceSettingsEs,
  ...queueEs,
  ...chatShellEs,
  ...chatExtraEs,
  ...chatThreadEs,
  ...chatMediaEs,
  ...chatStorageEs,
  ...chatEmbedsEs,
  ...chatPublicEs,
  ...chatBackdropEs,
  ...chatRoomEs,
  ...recapEs,
  ...recognizeEs,
  ...studioEs,
};

export default es;
