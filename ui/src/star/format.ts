import type {
  PayCardFailure,
  PayCodeError,
  PayMethodId,
  PayOrderFailure,
  PayRedeemFailure,
  PayRefFailure,
  PaySbpFailure,
  PaySharedFailure,
  PaySource,
  PaySourceCategory,
  PayTierId,
  PayTrialRefusal,
} from '../core/gen/rpc';
import type { MessageKey } from '../i18n';

export function passDate(epochSec: number | null | undefined): string {
  if (!epochSec || epochSec <= 0) return '—';
  const d = new Date(epochSec * 1000);
  const dd = String(d.getDate()).padStart(2, '0');
  const mm = String(d.getMonth() + 1).padStart(2, '0');
  return `${dd}.${mm}.${d.getFullYear()}`;
}

export function daysUntil(epochSec: number | null | undefined): number {
  if (!epochSec || epochSec <= 0) return 0;
  const diff = epochSec * 1000 - Date.now();
  if (diff <= 0) return 0;
  return Math.ceil(diff / 86_400_000);
}

export function monthsPlanKey(months: number): MessageKey {
  if (months >= 12) return 'spPlanYear';
  if (months >= 3) return 'spPlanQuarter';
  return 'spPlanMonth';
}

export function tierLabelKey(tier: PayTierId): MessageKey {
  if (tier === 'duo') return 'spTierDuo';
  if (tier === 'family') return 'spTierFamily';
  return 'spTierSolo';
}

const METHOD_TITLE: Record<PayMethodId, MessageKey> = {
  sbp: 'spMethodSbpTitle',
  card_ru: 'spMethodCardRuTitle',
  card_intl: 'spMethodCardIntlTitle',
  crypto: 'spMethodCryptoTitle',
  crypto_tg: 'spMethodCryptoTgTitle',
  stars: 'spMethodTgStarsTitle',
};

const METHOD_BODY: Record<PayMethodId, MessageKey> = {
  sbp: 'spMethodSbpBody',
  card_ru: 'spMethodCardRuBody',
  card_intl: 'spMethodCardIntlBody',
  crypto: 'spMethodCryptoBody',
  crypto_tg: 'spMethodCryptoTgBody',
  stars: 'spMethodTgStarsBody',
};

export function methodTitleKey(id: PayMethodId): MessageKey {
  return METHOD_TITLE[id];
}

export function methodBodyKey(id: PayMethodId): MessageKey {
  return METHOD_BODY[id];
}

export function bindLinkKey(id: PayMethodId): MessageKey {
  if (id === 'sbp') return 'spBindSbpLink';
  if (id === 'card_intl') return 'spBindCardIntlLink';
  return 'spBindCardRuLink';
}

export function bindLinkedKey(id: PayMethodId): MessageKey {
  if (id === 'sbp') return 'spBindSbpLinked';
  if (id === 'card_intl') return 'spBindCardIntlLinked';
  return 'spBindCardRuLinked';
}

export function bindRemoveYesKey(id: PayMethodId): MessageKey {
  if (id === 'sbp') return 'spBindSbpRemoveYes';
  if (id === 'card_intl') return 'spBindCardIntlRemoveYes';
  return 'spBindCardRuRemoveYes';
}

const SOURCE_KEYS: Record<PaySourceCategory, MessageKey> = {
  paid: 'spSourcePaid',
  code: 'spSourceCode',
  supporter: 'spSourceSupporter',
  admin: 'spSourceAdmin',
  community: 'spSourceCommunity',
  trial: 'spSourceTrial',
  referral: 'spSourceReferral',
  shared: 'spSourceShared',
  other: 'spSourceOther',
};

export function sourceLabelKey(cat: PaySourceCategory): MessageKey {
  return SOURCE_KEYS[cat] ?? 'spSourceOther';
}

export function primarySource(sources: PaySource[]): PaySource | null {
  let best: PaySource | null = null;
  for (const s of sources) {
    if (!best || s.ends_at > best.ends_at) best = s;
  }
  return best;
}

const ORDER_ERROR: Record<PayOrderFailure, MessageKey> = {
  declined: 'spOrderReasonDeclined',
  relink: 'spOrderReasonRelink',
  aborted: 'spOrderReasonAborted',
  expired: 'spOrderReasonExpired',
  confirm_closed: 'spOrderReasonConfirmClosed',
  bind_needed: 'spErrBindNeeded',
  charge_in_progress: 'spErrChargeInProgress',
  method_unavailable: 'spErrMethodUnavailable',
  member_of_plan: 'spErrMemberOfPlan',
  too_many_members: 'spErrTooManyMembers',
  offer_needs_bind: 'spErrOfferNeedsBind',
  offer_used: 'spErrOfferUsed',
  offer_device_used: 'spErrOfferDeviceUsed',
  offer_card_used: 'spErrOfferCardUsed',
  shape: 'spCheckoutError',
  network: 'spCheckoutError',
  generic: 'spCheckoutError',
};

export function orderFailureKey(err: PayOrderFailure | null): MessageKey {
  return err ? (ORDER_ERROR[err] ?? 'spCheckoutError') : 'spStatusFailedHint';
}

const CARD_ERROR: Record<PayCardFailure, MessageKey> = {
  busy: 'spCardFailBusy',
  limit: 'spCardFailLimit',
  unavailable: 'spCardFailUnavailable',
  bundle: 'spCardFailBundle',
  declined: 'spCardFailDeclined',
  rejected: 'spCardFailRejected',
  closed: 'spCardFailClosed',
  expired: 'spCardFailExpired',
  in_use: 'spCardFailInUse',
  page: 'spCardFailPage',
  timeout: 'spCardFailTimeout',
  network: 'spCardFailNetwork',
};

export function cardFailureKey(err: PayCardFailure): MessageKey {
  return CARD_ERROR[err];
}

const SBP_ERROR: Record<PaySbpFailure, MessageKey> = {
  exists: 'spBindSbpFailExists',
  qr: 'spBindSbpFailQr',
  ambiguous: 'spBindSbpFailAmbiguous',
  other: 'spBindSbpFailOther',
  limit: 'spBindSbpFailLimit',
  unavailable: 'spBindSbpFailUnavailable',
  network: 'spBindSbpFailNetwork',
};

export function sbpFailureKey(err: PaySbpFailure): MessageKey {
  return SBP_ERROR[err];
}

const TRIAL_ERROR: Record<PayTrialRefusal, MessageKey> = {
  used: 'spTrialRefusedUsed',
  has_star: 'spTrialRefusedHasStar',
  device_used: 'spTrialRefusedDeviceUsed',
  card_used: 'spTrialRefusedCardUsed',
  no_methods: 'spTrialRefusedNoMethods',
  failed: 'spTrialRefusedFailed',
};

export function trialRefusalKey(err: PayTrialRefusal | null): MessageKey {
  return err ? (TRIAL_ERROR[err] ?? 'spTrialRefusedNoMethods') : 'spTrialRefusedNoMethods';
}

const REDEEM_ERROR: Record<PayRedeemFailure, MessageKey> = {
  used: 'spRedeemErrUsed',
  unknown: 'spRedeemErrUnknown',
  revoked: 'spRedeemErrRevoked',
  expired: 'spRedeemErrExpired',
  generic: 'spRedeemErrGeneric',
};

const SHARED_ERROR: Record<PaySharedFailure, MessageKey> = {
  invite_invalid: 'spErrInviteInvalid',
  plan_full: 'spErrPlanFull',
  plan_expired: 'spErrPlanExpired',
  own_plan: 'spErrOwnPlan',
  owner_of_plan: 'spErrOwnerOfPlan',
  already_member: 'spErrAlreadyMember',
  in_other_plan: 'spErrInOtherPlan',
  member_of_plan: 'spErrMemberOfPlan',
  too_many_members: 'spErrTooManyMembers',
  removal_limit: 'spErrRemovalLimit',
  not_a_member: 'spErrNotAMember',
  generic: 'spErrGeneric',
};

export function sharedFailureKey(err: PaySharedFailure): MessageKey {
  return SHARED_ERROR[err] ?? 'spErrGeneric';
}

export function codeErrorKey(err: PayCodeError): MessageKey {
  return err.kind === 'redeem' ? REDEEM_ERROR[err.error] : SHARED_ERROR[err.error];
}

const REF_ERROR: Record<PayRefFailure, MessageKey> = {
  unknown: 'spRefUnknown',
  own: 'spRefOwn',
  not_first: 'spRefNotFirst',
  failed: 'spRefFailed',
};

export function refFailureKey(err: PayRefFailure): MessageKey {
  return REF_ERROR[err] ?? 'spRefFailed';
}

export function siteLegalUrl(page: 'offer' | 'refund', lang: string): string {
  return lang.startsWith('ru')
    ? `https://getsoundcloud.app/${page}`
    : `https://getsoundcloud.app/en/${page}`;
}
