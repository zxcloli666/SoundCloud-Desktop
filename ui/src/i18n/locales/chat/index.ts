import { chatEmbedsEn } from './embeds/en';
import { chatEmbedsEs } from './embeds/es';
import { chatEmbedsFr } from './embeds/fr';
import { chatEmbedsKo } from './embeds/ko';
import { chatEmbedsPt } from './embeds/pt';
import { chatEmbedsRu } from './embeds/ru';
import { chatEmbedsTr } from './embeds/tr';
import { chatExtraEn } from './extra/en';
import { chatExtraEs } from './extra/es';
import { chatExtraFr } from './extra/fr';
import { chatExtraKo } from './extra/ko';
import { chatExtraPt } from './extra/pt';
import { chatExtraRu } from './extra/ru';
import { chatExtraTr } from './extra/tr';
import { chatPublicEn } from './public/en';
import { chatPublicEs } from './public/es';
import { chatPublicFr } from './public/fr';
import { chatPublicKo } from './public/ko';
import { chatPublicPt } from './public/pt';
import { chatPublicRu } from './public/ru';
import { chatPublicTr } from './public/tr';
import { chatShellEn } from './shell/en';
import { chatShellEs } from './shell/es';
import { chatShellFr } from './shell/fr';
import { chatShellKo } from './shell/ko';
import { chatShellPt } from './shell/pt';
import { chatShellRu } from './shell/ru';
import { chatShellTr } from './shell/tr';
import { chatThreadEn } from './thread/en';
import { chatThreadEs } from './thread/es';
import { chatThreadFr } from './thread/fr';
import { chatThreadKo } from './thread/ko';
import { chatThreadPt } from './thread/pt';
import { chatThreadRu } from './thread/ru';
import { chatThreadTr } from './thread/tr';

export const chatEn = {
  ...chatShellEn,
  ...chatExtraEn,
  ...chatThreadEn,
  ...chatEmbedsEn,
  ...chatPublicEn,
};
export const chatRu = {
  ...chatShellRu,
  ...chatExtraRu,
  ...chatThreadRu,
  ...chatEmbedsRu,
  ...chatPublicRu,
};
export const chatTr = {
  ...chatShellTr,
  ...chatExtraTr,
  ...chatThreadTr,
  ...chatEmbedsTr,
  ...chatPublicTr,
};
export const chatKo = {
  ...chatShellKo,
  ...chatExtraKo,
  ...chatThreadKo,
  ...chatEmbedsKo,
  ...chatPublicKo,
};
export const chatPt = {
  ...chatShellPt,
  ...chatExtraPt,
  ...chatThreadPt,
  ...chatEmbedsPt,
  ...chatPublicPt,
};
export const chatEs = {
  ...chatShellEs,
  ...chatExtraEs,
  ...chatThreadEs,
  ...chatEmbedsEs,
  ...chatPublicEs,
};
export const chatFr = {
  ...chatShellFr,
  ...chatExtraFr,
  ...chatThreadFr,
  ...chatEmbedsFr,
  ...chatPublicFr,
};
