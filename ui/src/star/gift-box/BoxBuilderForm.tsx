import { memo, useMemo, useState } from 'react';
import type {
  GiftBoxCatalogPayload,
  GiftBoxPlanOption,
  GiftBoxTagOption,
  PayCurrency,
} from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { monthsPlanKey } from '../format';
import { DiscordRolePill, isDiscordRoleRarity, StarBonusPill } from '../tags-shop/TagPerksBadges';
import { formatGiftPrice, GIFT_THEMES, type GiftCollectionTab, type GiftThemeId } from './format';

const TABS: ReadonlyArray<{
  id: GiftCollectionTab;
  key: 'gbTabHer' | 'gbTabHim' | 'gbTabWinter' | 'gbTabLegendary' | 'gbTabAll';
}> = [
  { id: 'her', key: 'gbTabHer' },
  { id: 'him', key: 'gbTabHim' },
  { id: 'winter', key: 'gbTabWinter' },
  { id: 'legendary', key: 'gbTabLegendary' },
  { id: 'all', key: 'gbTabAll' },
];

const THEME_KEYS: Record<
  GiftThemeId,
  'gbThemeNewyear' | 'gbThemePink' | 'gbThemeNoir' | 'gbThemeCyber'
> = {
  newyear: 'gbThemeNewyear',
  pink_y2k: 'gbThemePink',
  noir_gold: 'gbThemeNoir',
  cyber: 'gbThemeCyber',
};

export const BoxBuilderForm = memo(function BoxBuilderForm({
  catalog,
  currency,
  planId,
  tagId,
  theme,
  fromName,
  message,
  onPlan,
  onTag,
  onTheme,
  onFrom,
  onMessage,
}: {
  catalog: GiftBoxCatalogPayload;
  currency: PayCurrency | string;
  planId: string | null;
  tagId: string | null;
  theme: GiftThemeId;
  fromName: string;
  message: string;
  onPlan: (id: string | null) => void;
  onTag: (id: string | null) => void;
  onTheme: (t: GiftThemeId) => void;
  onFrom: (v: string) => void;
  onMessage: (v: string) => void;
}) {
  const t = useT();
  const [tab, setTab] = useState<GiftCollectionTab>('her');
  const [query, setQuery] = useState('');

  const filteredTags = useMemo(() => {
    const q = query.trim().toLowerCase();
    return catalog.tags.filter((tag: GiftBoxTagOption) => {
      if (q) return tag.label.toLowerCase().includes(q) || tag.slug.toLowerCase().includes(q);
      if (tab === 'all') return true;
      return tag.collections.includes(tab);
    });
  }, [catalog.tags, query, tab]);

  return (
    <div className="sgb-col">
      <section className="sgb-card">
        <div className="sgb-card__head">
          <h3 className="sgb-card__title">{t('gbStepStar')}</h3>
          <span className="sgb-combo-badge">
            {t('gbComboBadge', { pct: catalog.combo_discount_pct })}
          </span>
        </div>
        <div className="sgb-plan-grid">
          <button
            type="button"
            className={planId === null ? 'sgb-plan-btn is-on' : 'sgb-plan-btn'}
            onClick={() => onPlan(null)}
          >
            <span className="sgb-plan-btn__name">{t('gbNoStar')}</span>
            <span className="sgb-plan-btn__sub">{t('gbOnlyTag')}</span>
          </button>
          {catalog.plans.map((p: GiftBoxPlanOption) => (
            <button
              key={p.id}
              type="button"
              className={planId === p.id ? 'sgb-plan-btn is-on' : 'sgb-plan-btn'}
              onClick={() => onPlan(p.id)}
            >
              {p.id === 'm12' ? (
                <span className="sgb-plan-btn__tag">{t('gbHit')}</span>
              ) : p.savings_pct > 0 ? (
                <span className="sgb-plan-btn__tag">-{p.savings_pct}%</span>
              ) : null}
              <span className="sgb-plan-btn__name">{t(monthsPlanKey(p.months))}</span>
              <span className="sgb-plan-btn__sub">
                {formatGiftPrice(p.price_rub, p.price_usd_cents, p.price_xtr, currency)}
              </span>
            </button>
          ))}
        </div>
      </section>

      <section className="sgb-card">
        <div className="sgb-card__head">
          <h3 className="sgb-card__title">{t('gbStepTag')}</h3>
          <span className="sgb-count-badge">{filteredTags.length}</span>
        </div>
        <div className="sgb-chips">
          {TABS.map((item) => (
            <button
              key={item.id}
              type="button"
              className={tab === item.id ? 'sgb-chip is-on' : 'sgb-chip'}
              onClick={() => setTab(item.id)}
            >
              {t(item.key)}
            </button>
          ))}
        </div>
        <input
          type="search"
          className="sgb-input"
          value={query}
          placeholder={t('gbSearchTags')}
          onChange={(e) => setQuery(e.target.value)}
        />
        <div className="sgb-tag-scroll-wrap">
          <div className="sgb-tag-grid">
            <button
              type="button"
              className={tagId === null ? 'sgb-tag-tile is-on' : 'sgb-tag-tile'}
              onClick={() => onTag(null)}
            >
              <span className="sgb-plan-btn__name">{t('gbNoTag')}</span>
              <span className="sgb-tag-tile__meta">0</span>
            </button>
            {filteredTags.map((tag) => (
              <button
                key={tag.id}
                type="button"
                className={tagId === tag.id ? 'sgb-tag-tile is-on' : 'sgb-tag-tile'}
                onClick={() => onTag(tag.id)}
              >
                <CustomTagPill label={tag.label} gradient={tag.gradient} style={tag.style} />
                <span className="sgb-tag-tile__meta">
                  <span>
                    {formatGiftPrice(tag.price_rub, tag.price_usd_cents, tag.price_xtr, currency)}
                  </span>
                  {tag.exclusive && <span className="sgb-exc">{t('gbExclusive')}</span>}
                </span>
                {((planId === null && (tag.star_bonus_days ?? 0) > 0) ||
                  isDiscordRoleRarity(tag.rarity)) && (
                  <span className="ts-tile__perks ts-tile__perks--start">
                    {planId === null && <StarBonusPill days={tag.star_bonus_days ?? 0} compact />}
                    {isDiscordRoleRarity(tag.rarity) && (
                      <DiscordRolePill rarity={tag.rarity} compact />
                    )}
                  </span>
                )}
              </button>
            ))}
          </div>
        </div>
      </section>

      <section className="sgb-card">
        <div className="sgb-card__head">
          <h3 className="sgb-card__title">{t('gbStepWrap')}</h3>
        </div>
        <div className="sgb-themes">
          {GIFT_THEMES.map((id) => (
            <button
              key={id}
              type="button"
              className={theme === id ? 'sgb-theme-btn is-on' : 'sgb-theme-btn'}
              onClick={() => onTheme(id)}
            >
              <span className={`sgb-swatch sgb-swatch--${id}`} />
              <span>{t(THEME_KEYS[id])}</span>
            </button>
          ))}
        </div>
        <div className="sgb-fields">
          <input
            type="text"
            maxLength={32}
            className="sgb-input"
            value={fromName}
            placeholder={t('gbFromPlaceholder')}
            onChange={(e) => onFrom(e.target.value)}
          />
          <textarea
            rows={2}
            maxLength={220}
            className="sgb-input"
            value={message}
            placeholder={t('gbMsgPlaceholder')}
            onChange={(e) => onMessage(e.target.value)}
          />
        </div>
      </section>
    </div>
  );
});
