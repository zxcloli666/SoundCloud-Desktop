import { memo, useCallback, useEffect, useMemo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type {
  NickStyleView,
  PayAura,
  PayAuraId,
  PayOrderSummary,
  TagShopPayload,
  UnlockedTagView,
} from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { NickStyleEditor } from '../../nick/NickStyleEditor';
import { useNickStyle } from '../../nick/useNickStyle';
import { TagPicker } from '../../tags/TagPicker';
import { ArrowRightIcon, CloseIcon, SparklesIcon } from '../../ui';
import { CustomTagPanel } from '../tags-shop/CustomTagPanel';
import { ShopCheckoutModal } from '../tags-shop/ShopCheckoutModal';
import { CheckoutPerksList } from '../tags-shop/TagPerksBadges';
import '../tags-shop/tags-shop.css';
import '../tags-shop/tags-shop-ui.css';
import '../tags-shop/tags-shop-perks.css';
import { StylePreviewStage } from './StylePreviewStage';
import './profile-style.css';

function makeCustomAura(hex: string): PayAura {
  return {
    id: 'custom',
    name: 'Custom',
    orbs: [hex, hex, hex],
    accent: [255, 85, 0],
    name_gradient: `linear-gradient(120deg, ${hex}, ${hex})`,
  };
}

export const ProfileStyleView = memo(function ProfileStyleView({
  onOpenShop,
}: {
  onOpenShop: () => void;
}) {
  const t = useT();
  const user = useSlice('auth.session', (s) => s?.user ?? null);
  const isPremium = useSlice('auth.session', (s) => s?.premium ?? false);
  const subPremium = useSlice('pay.subscription', (s) => s?.premium ?? false);
  const hasStar = isPremium || subPremium;

  const presets = useSlice('pay.aura_presets', (p) => p ?? []);
  const profileKey: `pay_profile:${string}` = user?.urn
    ? `pay_profile:${user.urn}`
    : 'pay_profile:';
  const payProfile = useSlice(profileKey, (p) => p ?? null);
  const savedNick = useNickStyle(user?.urn);

  const [nickDraft, setNickDraft] = useState<NickStyleView | null>(null);
  const [activeTag, setActiveTag] = useState<UnlockedTagView | null | undefined>(undefined);
  const [auraPick, setAuraPick] = useState<PayAura | null>(null);
  const [customHexDraft, setCustomHexDraft] = useState<string | null>(null);
  const [payload, setPayload] = useState<TagShopPayload | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);
  const [buyingCustom, setBuyingCustom] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    if (!user?.urn) return;
    void rpc('pay.profile_load', { urn: user.urn }).catch(() => {});
  }, [user?.urn]);

  const loadShop = useCallback(async () => {
    try {
      const next = await rpc('ui.tags_shop_load');
      setPayload(next);
    } catch {
      // Custom tag slot is optional when shop is temporarily unreachable.
    }
  }, []);

  useEffect(() => {
    void loadShop();
  }, [loadShop]);

  const activeAura = useMemo(() => {
    if (auraPick) return auraPick;
    if (payProfile?.aura) return payProfile.aura;
    return presets[0] ?? null;
  }, [auraPick, payProfile?.aura, presets]);

  const customHex = customHexDraft ?? payProfile?.custom_hex ?? '#a855f7';

  const handlePickAura = useCallback(
    (id: PayAuraId) => {
      const match = presets.find((p) => p.id === id);
      if (match) setAuraPick(match);
      void rpc('pay.aura_pick', { id }).catch(() => {});
    },
    [presets],
  );

  const handlePickCustomAura = useCallback((hex: string) => {
    setCustomHexDraft(hex);
    setAuraPick(makeCustomAura(hex));
    void rpc('pay.aura_pick_custom', { hex }).catch(() => {});
  }, []);

  const handleCustomSlotGranted = useCallback(
    (order: PayOrderSummary) => {
      setBuyingCustom(false);
      setRefreshKey((k) => k + 1);
      const bonus = order.shop_result?.bonus_star_days ?? 0;
      const bonusSuffix =
        bonus > 0 ? ` ${t('shopStarBonusGranted').replace('{days}', String(bonus))}` : '';
      if (order.shop_result?.submission) {
        setNotice(`${t('shopCaseJackpotReady')}${bonusSuffix}`);
      }
      void loadShop();
    },
    [loadShop, t],
  );

  return (
    <div className="ps-page" data-ui="profile-style-page">
      <StylePreviewStage
        userUrn={user?.urn ?? null}
        username={user?.username ?? 'SoundCloud'}
        avatarUrl={user?.avatar_url ?? null}
        hasStar={hasStar}
        aura={activeAura}
        presets={presets}
        customHex={customHex}
        nickDraft={nickDraft ?? savedNick}
        activeTag={activeTag}
        onPickAura={handlePickAura}
        onPickCustomAura={handlePickCustomAura}
      />

      {notice && (
        <div className="ts-notice">
          <span>{notice}</span>
          <button
            type="button"
            className="ts-icon-btn"
            aria-label={t('shopClose')}
            onClick={() => setNotice(null)}
          >
            <CloseIcon size={13} />
          </button>
        </div>
      )}

      <NickStyleEditor hidePreview onPreviewChange={setNickDraft} />

      <section className="ps-section" data-ui="profile-style-tags">
        <div className="ts-block__head">
          <h2 className="ts-block__title">
            <SparklesIcon size={15} />
            <span>{t('shopMyTagsTitle')}</span>
          </h2>
          <button type="button" className="ts-btn ts-btn--ghost" onClick={onOpenShop}>
            <span>{t('styleOpenShop')}</span>
            <ArrowRightIcon size={12} />
          </button>
        </div>
        <div className="ps-tags-dock">
          <TagPicker refreshKey={refreshKey} showEmptyHint onPick={setActiveTag} />
        </div>
      </section>

      {payload && (
        <CustomTagPanel
          config={payload.custom_tag}
          methods={payload.methods}
          onBuySlot={() => setBuyingCustom(true)}
          onSubmitted={() => {
            setRefreshKey((k) => k + 1);
            void loadShop();
          }}
        />
      )}

      {buyingCustom && payload && (
        <ShopCheckoutModal
          title={t('shopCustomTitle')}
          subtitle={
            (payload.custom_tag.star_bonus_days ?? 0) > 0
              ? t('shopStarBonus').replace('{days}', String(payload.custom_tag.star_bonus_days))
              : undefined
          }
          perks={
            <CheckoutPerksList
              starDays={payload.custom_tag.star_bonus_days ?? 0}
              discordKind="custom"
              rarity="legendary"
            />
          }
          productKind="custom_tag_slot"
          productRef={null}
          prices={payload.custom_tag}
          methods={payload.methods}
          onClose={() => setBuyingCustom(false)}
          onGranted={handleCustomSlotGranted}
        />
      )}
    </div>
  );
});
