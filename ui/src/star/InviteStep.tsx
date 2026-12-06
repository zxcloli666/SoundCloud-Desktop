import { memo } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import { AccentSpinner, StarTitle } from './StarPrimitives';
import { CodeChip, CopyBtn } from './StarWidgets';

export const InviteStep = memo(function InviteStep() {
  const t = useT();
  const loading = useSlice('pay.growth', (g) => g?.referral_loading ?? false);
  const data = useSlice('pay.growth', (g) => g?.referral ?? null);

  if (loading && !data) return <AccentSpinner />;
  if (!data) return <p className="sp-error-text">{t('spLoadError')}</p>;

  return (
    <div data-ui="star-invite">
      <StarTitle>{t('spInviteTitle', { days: data.bonus_days })}</StarTitle>
      <div className="sp-invite-code">
        <CodeChip code={data.code} big />
        <CopyBtn
          text={t('spInviteShareText', { code: data.code, days: data.bonus_days })}
          label={t('spInviteCopy')}
        />
      </div>
      <div className="sp-invite-bars">
        {Array.from({ length: data.cap }, (_, i) => (
          <span key={i} className={i < data.invited ? 'sp-invite-bar is-lit' : 'sp-invite-bar'} />
        ))}
      </div>
      <div className="sp-invite-foot sp-tabular">
        <span>{t('spInviteFriends', { count: data.invited, cap: data.cap })}</span>
        <span className="sp-invite-foot__earned">
          {t('spInviteEarned', { count: data.days_earned })}
        </span>
      </div>
    </div>
  );
});
