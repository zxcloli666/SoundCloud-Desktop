import type { PayText } from '../core/gen/rpc';
import type { MessageKey } from '../i18n';

const KEY_MAP: Record<string, MessageKey> = {
  'pay.moment_try_free': 'starMomentTryFree',
  'pay.moment_get_star': 'starMomentGetStar',
  'pay.moment_extend': 'starMomentExtend',
  'pay.moment_gift': 'starMomentGift',
  'pay.moment_invite': 'starMomentInvite',
  'pay.moment_later': 'starMomentLater',
  'pay.moment_charge_keep': 'starMomentChargeKeep',
  'pay.moment_expiry_left': 'starMomentExpiryLeft',
  'pay.moment_year_cta': 'starMomentYearCta',
  'pay.moment_year_saved': 'starMomentYearSaved',
  'pay.moment_winback_title': 'starMomentWinbackTitle',
  'pay.moment_winback_sound_star': 'starMomentWinbackSoundStar',
  'pay.moment_winback_sound_free': 'starMomentWinbackSoundFree',
  'pay.moment_winback_go_plus_star': 'starMomentWinbackGoPlusStar',
  'pay.moment_winback_go_plus_free': 'starMomentWinbackGoPlusFree',
  'pay.moment_winback_sync_star': 'starMomentWinbackSyncStar',
  'pay.moment_winback_sync_free': 'starMomentWinbackSyncFree',
  'pay.offer_proof': 'starOfferProof',
  'pay.offer_first_one': 'starOfferFirstOne',
  'pay.offer_first_two': 'starOfferFirstTwo',
  'pay.offer_renews': 'starOfferRenews',
  'pay.offer_until': 'starOfferUntil',
  'pay.offer_left': 'starOfferLeft',
  'pay.offer_take': 'starOfferTake',
};

export function formatPayText(
  text: PayText | null | undefined,
  t: (key: MessageKey, vars?: Record<string, string | number>) => string,
): string {
  if (!text) return '';
  const mapped = KEY_MAP[text.key];
  const vars: Record<string, string | number> = { ...text.args };
  if (text.count != null) vars.count = text.count;
  if (mapped) return t(mapped, vars);
  return text.key;
}
