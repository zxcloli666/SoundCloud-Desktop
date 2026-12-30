import { memo, useCallback, useEffect, useState } from 'react';
import { rpc } from '../../core';
import type { GiftBoxInspectPayload, GiftBoxTagView } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { CloseIcon } from '../../ui';
import { monthsPlanKey } from '../format';
import { StarBtn } from '../StarPrimitives';
import { BoxStage3D } from './BoxStage3D';
import { daysToMonths } from './format';

export const BoxUnboxModal = memo(function BoxUnboxModal({
  token,
  onClose,
  onClaimed,
}: {
  token: string;
  onClose: () => void;
  onClaimed: () => void;
}) {
  const t = useT();
  const [data, setData] = useState<GiftBoxInspectPayload | null>(null);
  const [loading, setLoading] = useState(true);
  const [opened, setOpened] = useState(false);
  const [burstKey, setBurstKey] = useState(0);
  const [repId, setRepId] = useState<string | null>(null);
  const [claiming, setClaiming] = useState(false);
  const [claimedTag, setClaimedTag] = useState<GiftBoxTagView | null>(null);
  const [equipped, setEquipped] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const next = await rpc('ui.gift_box_inspect', { token });
      setData(next);
      const firstRep = next.replacement_tags[0];
      if (firstRep) {
        setRepId(firstRep.id);
      }
      if (next.gift_box.status === 'claimed') {
        setOpened(true);
      }
    } catch (e) {
      setError(e instanceof Error ? e.message : t('gbNotFound'));
    } finally {
      setLoading(false);
    }
  }, [t, token]);

  useEffect(() => {
    void load();
  }, [load]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);

  const handleOpen = useCallback(() => {
    if (opened) return;
    setOpened(true);
    setBurstKey((k) => k + 1);
  }, [opened]);

  const handleClaim = useCallback(async () => {
    if (!data || claiming) return;
    setClaiming(true);
    setError(null);
    try {
      const res = await rpc('ui.gift_box_claim', {
        token: data.gift_box.token,
        replacement_tag_sku_id: data.already_owned_tag ? repId : null,
      });
      if (res.gift_box) {
        setData({ ...data, gift_box: res.gift_box, already_owned_tag: false });
      }
      setClaimedTag(res.granted_tag);
      setBurstKey((k) => k + 1);
      onClaimed();
    } catch (e) {
      setError(e instanceof Error ? e.message : t('gbPayError'));
    } finally {
      setClaiming(false);
    }
  }, [claiming, data, onClaimed, repId, t]);

  const handleEquipTag = useCallback(async () => {
    if (!claimedTag) return;
    try {
      const list = await rpc('ui.tags_my_list');
      const found = list.unlocked.find((item) => item.slug === claimedTag.slug);
      if (found) {
        await rpc('ui.tags_set_active', { tag_id: found.id });
        setEquipped(true);
      }
    } catch {
      // ignore
    }
  }, [claimedTag]);

  const box = data?.gift_box ?? null;
  const activeTag = claimedTag ?? box?.granted_tag ?? box?.tag ?? null;
  const isClaimed = box?.status === 'claimed';

  return (
    <div className="sgb-modal-backdrop" role="dialog" aria-modal="true" onClick={onClose}>
      <div className="sgb-modal" onClick={(e) => e.stopPropagation()}>
        <div className="sgb-modal__head">
          <h3 className="sgb-card__title">STAR BOX</h3>
          <button
            type="button"
            className="ts-icon-btn"
            aria-label={t('shopClose')}
            onClick={onClose}
          >
            <CloseIcon size={14} />
          </button>
        </div>

        {loading ? (
          <div className="ts-state-box">{t('shopLoading')}</div>
        ) : !box ? (
          <p className="sgb-err">{error ?? t('gbNotFound')}</p>
        ) : (
          <>
            <BoxStage3D
              theme={box.theme}
              open={opened || isClaimed}
              burstKey={burstKey}
              onClick={!opened ? handleOpen : undefined}
            />

            <div style={{ textAlign: 'center' }}>
              <h4 style={{ margin: '0 0 4px', fontSize: 17 }}>
                {isClaimed
                  ? t('gbClaimedTitle')
                  : !opened
                    ? box.from_name
                      ? t('gbSealedFrom', { name: box.from_name })
                      : t('gbSealedTitle')
                    : t('gbInsideTitle')}
              </h4>
              {box.message && <p className="sgb-postcard__msg">{box.message}</p>}
            </div>

            {(opened || isClaimed) && (
              <div style={{ display: 'grid', gap: 8 }}>
                {box.period_days > 0 && (
                  <div className="sgb-reward">
                    <strong>★ STAR · {t(monthsPlanKey(daysToMonths(box.period_days)))}</strong>
                    <span className="sgb-star-chip">+{box.period_days}d</span>
                  </div>
                )}
                {(box.bonus_star_days ?? 0) > 0 && (
                  <div className="sgb-reward">
                    <strong>★ STAR</strong>
                    <span className="sgb-star-chip">+{box.bonus_star_days}d</span>
                  </div>
                )}
                {activeTag && (
                  <div className="sgb-reward">
                    <strong>{t('gbTagReward')}</strong>
                    <CustomTagPill
                      label={activeTag.label}
                      gradient={activeTag.gradient}
                      style={activeTag.style}
                    />
                  </div>
                )}
              </div>
            )}

            {opened && !isClaimed && data?.already_owned_tag && (
              <div className="sgb-dup-box">
                <strong style={{ fontSize: 13 }}>
                  {t('gbDupTitle', { tag: box.tag?.label ?? '' })}
                </strong>
                {data.replacement_tags.length > 0 ? (
                  <>
                    <p className="sgb-plan-btn__sub" style={{ margin: '4px 0 8px' }}>
                      {t('gbDupSub')}
                    </p>
                    <div className="sgb-tag-grid" style={{ maxHeight: 160 }}>
                      {data.replacement_tags.map((r) => (
                        <button
                          key={r.id}
                          type="button"
                          className={repId === r.id ? 'sgb-tag-tile is-on' : 'sgb-tag-tile'}
                          onClick={() => setRepId(r.id)}
                        >
                          <CustomTagPill label={r.label} gradient={r.gradient} style={r.style} />
                        </button>
                      ))}
                    </div>
                  </>
                ) : (
                  <p className="sgb-plan-btn__sub" style={{ margin: '4px 0 0' }}>
                    {t('gbDupFallback', { days: data.fallback_compensation_days })}
                  </p>
                )}
              </div>
            )}

            {error && <p className="sgb-err">{error}</p>}

            <div className="sgb-mine-acts" style={{ justifyContent: 'center' }}>
              {!opened && !isClaimed ? (
                <StarBtn tone="primary" onClick={handleOpen}>
                  {t('gbOpenNow')}
                </StarBtn>
              ) : !isClaimed ? (
                <StarBtn tone="primary" disabled={claiming} onClick={() => void handleClaim()}>
                  {claiming ? t('gbClaiming') : t('gbClaimBtn')}
                </StarBtn>
              ) : (
                <>
                  {claimedTag && !equipped && (
                    <StarBtn tone="primary" onClick={() => void handleEquipTag()}>
                      {t('gbEquipNow')}
                    </StarBtn>
                  )}
                  {equipped && (
                    <span className="sgb-status sgb-status--claimed">{t('gbEquipped')}</span>
                  )}
                  <StarBtn tone="ghost" onClick={onClose}>
                    {t('shopClose')}
                  </StarBtn>
                </>
              )}
            </div>
          </>
        )}
      </div>
    </div>
  );
});
