import { memo } from 'react';
import { rpc } from '../../core';
import type { GiftBoxPublicView } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { monthsPlanKey } from '../format';
import { GiftIcon } from '../StarIcons';
import { StarBtn } from '../StarPrimitives';
import { CopyBtn } from '../StarWidgets';
import { daysToMonths } from './format';

export const MyGiftBoxes = memo(function MyGiftBoxes({
  items,
  loading,
  onPreview,
  onBuildNew,
}: {
  items: ReadonlyArray<GiftBoxPublicView>;
  loading: boolean;
  onPreview: (token: string) => void;
  onBuildNew: () => void;
}) {
  const t = useT();

  if (loading && items.length === 0) {
    return <div className="ts-state-box">{t('shopLoading')}</div>;
  }

  if (items.length === 0) {
    return (
      <div className="sgb-card" style={{ textAlign: 'center', padding: 28 }}>
        <p className="sgb-plan-btn__sub" style={{ marginBottom: 12 }}>
          {t('gbMineEmpty')}
        </p>
        <StarBtn tone="primary" onClick={onBuildNew}>
          <GiftIcon size={14} />
          {t('gbTabBuild')}
        </StarBtn>
      </div>
    );
  }

  return (
    <div className="sgb-mine-list">
      {items.map((box) => {
        const claimed = box.status === 'claimed';
        return (
          <article key={box.token} className="sgb-mine-card">
            <div className="sgb-mine-head">
              <strong style={{ fontSize: 13 }}>{box.code}</strong>
              <span
                className={
                  claimed ? 'sgb-status sgb-status--claimed' : 'sgb-status sgb-status--sealed'
                }
              >
                {claimed ? t('gbStatusClaimed') : t('gbStatusSealed')}
              </span>
            </div>

            <div className="sgb-inside">
              {box.period_days > 0 && (
                <span className="sgb-star-chip">
                  ★ STAR · {t(monthsPlanKey(daysToMonths(box.period_days)))}
                </span>
              )}
              {box.tag && (
                <CustomTagPill
                  label={box.tag.label}
                  gradient={box.tag.gradient}
                  style={box.tag.style}
                />
              )}
            </div>

            {box.message && <p className="sgb-postcard__msg">{box.message}</p>}

            <div className="sgb-mine-acts">
              <CopyBtn text={box.share_url} label={t('gbCopyLink')} tone="ghost" size="sm" />
              <StarBtn tone="ghost" size="sm" onClick={() => onPreview(box.token)}>
                {t('gbPreviewBtn')}
              </StarBtn>
              <StarBtn
                tone="ghost"
                size="sm"
                onClick={() => void rpc('opener.open_url', { url: box.share_url }).catch(() => {})}
              >
                {t('gbOpenWeb')}
              </StarBtn>
            </div>
          </article>
        );
      })}
    </div>
  );
});
