import { memo, useCallback, useEffect, useMemo, useState } from 'react';
import { rpc } from '../../core';
import type { GiftBoxCatalogPayload, GiftBoxPublicView } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { monthsPlanKey } from '../format';
import { GiftIcon } from '../StarIcons';
import { StarBtn } from '../StarPrimitives';
import { DiscordRolePill, isDiscordRoleRarity, StarBonusPill } from '../tags-shop/TagPerksBadges';
import '../tags-shop/tags-shop-ui.css';
import '../tags-shop/tags-shop-perks.css';
import { BoxBuilderForm } from './BoxBuilderForm';
import { BoxCheckoutModal } from './BoxCheckoutModal';
import { BoxStage3D } from './BoxStage3D';
import { BoxUnboxModal } from './BoxUnboxModal';
import { calcGiftQuote, formatGiftPrice, type GiftThemeId } from './format';
import { MyGiftBoxes } from './MyGiftBoxes';
import './gift-box.css';

type SubTab = 'build' | 'mine' | 'open';

export const GiftBoxView = memo(function GiftBoxView() {
  const t = useT();
  const [subTab, setSubTab] = useState<SubTab>('build');
  const [catalog, setCatalog] = useState<GiftBoxCatalogPayload | null>(null);
  const [mine, setMine] = useState<GiftBoxPublicView[]>([]);
  const [loading, setLoading] = useState(true);
  const [mineLoading, setMineLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const [planId, setPlanId] = useState<string | null>('m12');
  const [tagId, setTagId] = useState<string | null>(null);
  const [theme, setTheme] = useState<GiftThemeId>('newyear');
  const [fromName, setFromName] = useState('');
  const [message, setMessage] = useState('');
  const [checkoutOpen, setCheckoutOpen] = useState(false);
  const [openInput, setOpenInput] = useState('');
  const [unboxToken, setUnboxToken] = useState<string | null>(null);

  const loadCatalog = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const next = await rpc('ui.gift_box_catalog');
      setCatalog(next);
      setTagId((cur) => {
        if (cur) return cur;
        const featured = next.tags.find((x) => x.slug === 'y2k_princess') ?? next.tags[0];
        return featured?.id ?? null;
      });
    } catch (e) {
      setError(e instanceof Error ? e.message : t('shopLoadError'));
    } finally {
      setLoading(false);
    }
  }, [t]);

  const loadMine = useCallback(async () => {
    setMineLoading(true);
    try {
      const res = await rpc('ui.gift_box_mine');
      setMine(res.gift_boxes);
    } catch {
      // ignore
    } finally {
      setMineLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadCatalog();
    void loadMine();
  }, [loadCatalog, loadMine]);

  const activePlan = useMemo(
    () => catalog?.plans.find((p) => p.id === planId) ?? null,
    [catalog, planId],
  );
  const activeTag = useMemo(
    () => catalog?.tags.find((x) => x.id === tagId) ?? null,
    [catalog, tagId],
  );
  const currency = catalog?.methods[0]?.currency ?? 'RUB';
  const quote = useMemo(
    () => calcGiftQuote(activePlan, activeTag, catalog?.combo_discount_pct ?? 10),
    [activePlan, activeTag, catalog?.combo_discount_pct],
  );

  const openCode = () => {
    const trimmed = openInput.trim();
    if (!trimmed) return;
    setUnboxToken(trimmed);
  };

  return (
    <div className="sgb-page" data-ui="star-gift-box">
      <div className="sgb-subnav">
        <div className="sgb-pills" role="tablist">
          <button
            type="button"
            role="tab"
            aria-selected={subTab === 'build'}
            className={subTab === 'build' ? 'sgb-pill is-on' : 'sgb-pill'}
            onClick={() => setSubTab('build')}
          >
            <GiftIcon size={13} />
            <span>{t('gbTabBuild')}</span>
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={subTab === 'mine'}
            className={subTab === 'mine' ? 'sgb-pill is-on' : 'sgb-pill'}
            onClick={() => {
              setSubTab('mine');
              void loadMine();
            }}
          >
            <span>
              {t('gbTabMine')}
              {mine.length > 0 ? ` (${mine.length})` : ''}
            </span>
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={subTab === 'open'}
            className={subTab === 'open' ? 'sgb-pill is-on' : 'sgb-pill'}
            onClick={() => setSubTab('open')}
          >
            <span>{t('gbTabOpen')}</span>
          </button>
        </div>
      </div>

      {subTab === 'mine' ? (
        <MyGiftBoxes
          items={mine}
          loading={mineLoading}
          onPreview={(tok) => setUnboxToken(tok)}
          onBuildNew={() => setSubTab('build')}
        />
      ) : subTab === 'open' ? (
        <section className="sgb-card sgb-open-box">
          <h3 className="sgb-card__title">{t('gbOpenByCodeTitle')}</h3>
          <p className="sgb-plan-btn__sub">{t('gbOpenByCodeSub')}</p>
          <div className="sgb-open-row">
            <input
              type="text"
              className="sgb-input"
              value={openInput}
              placeholder="SB-XXXX-XXXX / https://getsoundcloud.app/gift/..."
              onChange={(e) => setOpenInput(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') openCode();
              }}
            />
            <StarBtn tone="primary" disabled={!openInput.trim()} onClick={openCode}>
              {t('gbOpenNow')}
            </StarBtn>
          </div>
        </section>
      ) : loading && !catalog ? (
        <div className="ts-state-box">{t('shopLoading')}</div>
      ) : error && !catalog ? (
        <div className="ts-state-box ts-state-box--error">
          <span>{error}</span>
          <StarBtn tone="primary" onClick={() => void loadCatalog()}>
            {t('spRetry')}
          </StarBtn>
        </div>
      ) : catalog ? (
        <div className="sgb-grid">
          <BoxBuilderForm
            catalog={catalog}
            currency={currency}
            planId={planId}
            tagId={tagId}
            theme={theme}
            fromName={fromName}
            message={message}
            onPlan={setPlanId}
            onTag={setTagId}
            onTheme={setTheme}
            onFrom={setFromName}
            onMessage={setMessage}
          />

          <aside className="sgb-card sgb-card--preview">
            <BoxStage3D theme={theme} />
            <div className="sgb-preview-body">
              <div className="sgb-inside">
                {activePlan && (
                  <span className="sgb-star-chip">
                    ★ STAR · {t(monthsPlanKey(activePlan.months))}
                  </span>
                )}
                {activeTag && (
                  <CustomTagPill
                    label={activeTag.label}
                    gradient={activeTag.gradient}
                    style={activeTag.style}
                  />
                )}
                {!activePlan && activeTag && (activeTag.star_bonus_days ?? 0) > 0 && (
                  <StarBonusPill days={activeTag.star_bonus_days} />
                )}
                {activeTag && isDiscordRoleRarity(activeTag.rarity) && (
                  <DiscordRolePill rarity={activeTag.rarity} showName />
                )}
              </div>

              <div className="sgb-postcard">
                <div className="sgb-postcard__from">
                  {t('gbFromPrefix')} {fromName.trim() || t('gbFromAnon')}
                </div>
                <div className="sgb-postcard__msg">{message.trim() || t('gbMsgPlaceholder')}</div>
              </div>

              <div className="sgb-summary">
                {quote.pct > 0 && (
                  <div className="sgb-row sgb-row--disc">
                    <span>{t('gbComboDiscount', { pct: quote.pct })}</span>
                    <span>
                      -
                      {formatGiftPrice(
                        quote.subRub - quote.totRub,
                        quote.subUsd - quote.totUsd,
                        quote.subXtr - quote.totXtr,
                        currency,
                      )}
                    </span>
                  </div>
                )}
                <div className="sgb-row sgb-row--total">
                  <span>{t('gbTotal')}</span>
                  <span>{formatGiftPrice(quote.totRub, quote.totUsd, quote.totXtr, currency)}</span>
                </div>
              </div>

              <StarBtn
                tone="primary"
                disabled={!activePlan && !activeTag}
                onClick={() => setCheckoutOpen(true)}
              >
                <GiftIcon size={15} />
                {!activePlan && !activeTag
                  ? t('gbPickSomething')
                  : `${t('gbPayAndSeal')} · ${formatGiftPrice(quote.totRub, quote.totUsd, quote.totXtr, currency)}`}
              </StarBtn>
            </div>
          </aside>
        </div>
      ) : null}

      {checkoutOpen && catalog && (
        <BoxCheckoutModal
          payload={{
            plan_id: activePlan?.id ?? null,
            tag_sku_id: activeTag?.id ?? null,
            tag_slug: activeTag?.slug ?? null,
            theme,
            from_name: fromName.trim() || null,
            message: message.trim() || null,
          }}
          prices={{ rub: quote.totRub, usdCents: quote.totUsd, xtr: quote.totXtr }}
          methods={catalog.methods}
          theme={theme}
          onClose={() => setCheckoutOpen(false)}
          onSealed={() => void loadMine()}
        />
      )}

      {unboxToken && (
        <BoxUnboxModal
          token={unboxToken}
          onClose={() => setUnboxToken(null)}
          onClaimed={() => void loadMine()}
        />
      )}
    </div>
  );
});
