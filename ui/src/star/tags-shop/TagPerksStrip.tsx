import { memo, useEffect, useMemo, useRef } from 'react';
import { APP_LINKS, rpc, useSlice } from '../../core';
import type { TagShopPayload } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { ActivityIcon, StarIcon } from '../../ui';
import { DiscordMarkIcon } from '../StarIcons';
import './tags-shop-perks.css';

function computeStarBonusRange(payload: TagShopPayload | null): string | null {
  if (!payload) return null;
  const values: number[] = [];
  for (const sku of payload.skus) {
    if (sku.sale_mode === 'case_only') continue;
    if ((sku.star_bonus_days ?? 0) > 0) values.push(sku.star_bonus_days);
  }
  for (const tagCase of payload.cases) {
    if ((tagCase.star_bonus_days ?? 0) > 0) values.push(tagCase.star_bonus_days);
  }
  if (payload.custom_tag.enabled && (payload.custom_tag.star_bonus_days ?? 0) > 0) {
    values.push(payload.custom_tag.star_bonus_days);
  }
  if (values.length === 0) return null;
  const min = Math.min(...values);
  const max = Math.max(...values);
  return min === max ? String(min) : `${min}-${max}`;
}

export const TagPerksStrip = memo(function TagPerksStrip({
  payload,
}: {
  payload: TagShopPayload | null;
}) {
  const t = useT();
  const payLinked = useSlice('pay.discord', (d) => d?.linked ?? false);
  const accountLoaded = useSlice('auth.account', (a) => a?.loaded ?? false);
  const accountDiscordLinked = useSlice(
    'auth.account',
    (a) => a?.providers.some((item) => item.provider === 'discord') ?? false,
  );
  const provPhase = useSlice('login.provider', (p) => p?.phase ?? 'idle');
  const provName = useSlice('login.provider', (p) => p?.provider ?? null);
  const provMode = useSlice('login.provider', (p) => p?.mode ?? null);
  const prevProvPhase = useRef(provPhase);

  useEffect(() => {
    if (!accountLoaded) {
      void rpc('auth.account_refresh').catch(() => {});
    }
  }, [accountLoaded]);

  useEffect(() => {
    const prev = prevProvPhase.current;
    prevProvPhase.current = provPhase;
    if (prev !== 'done' && provPhase === 'done' && provName === 'discord' && provMode === 'link') {
      void rpc('pay.refresh_subscription').catch(() => {});
    }
  }, [provPhase, provName, provMode]);

  const linked = payLinked || accountDiscordLinked;
  const pending = provName === 'discord' && (provPhase === 'starting' || provPhase === 'waiting');
  const starRange = useMemo(() => computeStarBonusRange(payload), [payload]);

  const handleDiscordAction = () => {
    if (linked) {
      void rpc('opener.open_url', { url: APP_LINKS.discord }).catch(() => {});
      return;
    }
    void rpc('login.start_provider', { provider: 'discord', mode: 'link' }).catch(() => {});
  };

  return (
    <section className={starRange ? 'ts-perks' : 'ts-perks ts-perks--two'} data-ui="tag-shop-perks">
      {starRange && (
        <div className="ts-perk ts-perk--star">
          <div className="ts-perk__top">
            <span className="ts-perk__ico">
              <StarIcon size={13} filled />
            </span>
            <span className="ts-perk__title">
              {t('shopPerkStarTitle').replace('{range}', starRange)}
            </span>
          </div>
          <p className="ts-perk__desc">{t('shopPerkStarDesc')}</p>
        </div>
      )}

      <div className="ts-perk ts-perk--discord">
        <div className="ts-perk__top">
          <span className="ts-perk__ico">
            <DiscordMarkIcon size={13} />
          </span>
          <span className="ts-perk__title">{t('shopPerkDiscordTitle')}</span>
          <div className="ts-perk__roles">
            <span className="ts-ds-role ts-ds-role--epic">◈ Epic</span>
            <span className="ts-ds-role ts-ds-role--legendary">✦ Legendary</span>
          </div>
          <button
            type="button"
            className="ts-perk__act"
            disabled={pending}
            onClick={handleDiscordAction}
          >
            {linked ? t('shopPerkDiscordOpen') : t('shopPerkDiscordLink')}
          </button>
        </div>
        <p className="ts-perk__desc">{t('shopPerkDiscordDesc')}</p>
      </div>

      <div className="ts-perk ts-perk--boost">
        <div className="ts-perk__top">
          <span className="ts-perk__ico">
            <ActivityIcon size={13} />
          </span>
          <span className="ts-perk__title">{t('shopPerkBoostTitle')}</span>
        </div>
        <p className="ts-perk__desc">{t('shopPerkBoostDesc')}</p>
      </div>
    </section>
  );
});
