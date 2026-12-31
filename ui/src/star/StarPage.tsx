import { memo, useCallback, useEffect } from 'react';
import { rpc, useCapabilities, useSlice } from '../core';
import type { PayStep } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { navigate, useSearch } from '../router';
import { CardPane } from './CardPane';
import { GiftsStep } from './GiftsStep';
import { GiftBoxView } from './gift-box/GiftBoxView';
import { InviteStep } from './InviteStep';
import { ManageView } from './ManageView';
import { MethodPanel } from './MethodPanel';
import { consumePendingOpen, type StarTab } from './openStar';
import { PassSummary } from './PassSummary';
import { PayStage } from './PayStage';
import { PerkChips } from './PerkChips';
import { PromoBanner } from './PromoBanner';
import { ProfileStyleView } from './profile-style/ProfileStyleView';
import { Receipt } from './Receipt';
import { RedeemStep } from './RedeemStep';
import { SbpPane } from './SbpPane';
import { SharedStep } from './SharedStep';
import { StarHeader } from './StarHeader';
import { StarLabel, StarPanel } from './StarPrimitives';
import { LegalNote } from './StarWidgets';
import { SuccessView } from './SuccessView';
import { TermPanel } from './TermPanel';
import { TrialPane } from './TrialPane';
import { TagShopView } from './tags-shop/TagShopView';
import { WhoPanel } from './WhoPanel';
import './star.css';
import './star-who.css';
import './star-method.css';
import './star-receipt.css';
import './star-pay.css';
import './star-card.css';
import './star-card-steps.css';
import './star-deep.css';
import './star-shared.css';
import './star-cards.css';
import './star-pass.css';
import './star-partner.css';
import './star-promo.css';

const ChooseView = memo(function ChooseView() {
  const t = useT();
  return (
    <>
      <ProfileScope id="star-promo">
        <PromoBanner />
      </ProfileScope>
      <ProfileScope id="star-who">
        <WhoPanel />
      </ProfileScope>
      <ProfileScope id="star-term">
        <TermPanel />
      </ProfileScope>
      <ProfileScope id="star-method">
        <MethodPanel />
      </ProfileScope>
      <StarPanel data-ui="star-perks-panel">
        <StarLabel>{t('spPerksTitle')}</StarLabel>
        <PerkChips />
      </StarPanel>
    </>
  );
});

const DeepStep = memo(function DeepStep({ step }: { step: PayStep }) {
  const buying = useSlice('pay.chooser', (c) => c?.buying ?? false);
  const premium = useSlice('pay.subscription', (s) => s?.premium ?? false);
  const showLegal = !buying && premium && (step === 'card' || step === 'sbp' || step === 'trial');

  return (
    <StarPanel data-ui="star-step" step={step}>
      {step === 'card' && <CardPane />}
      {step === 'sbp' && <SbpPane />}
      {step === 'trial' && <TrialPane />}
      {step === 'plan' && <SharedStep />}
      {step === 'redeem' && <RedeemStep />}
      {step === 'invite' && <InviteStep />}
      {step === 'gifts' && <GiftsStep />}
      {showLegal && <LegalNote />}
    </StarPanel>
  );
});

const StarMain = memo(function StarMain() {
  const view = useSlice('pay.chooser', (c) => {
    const step = c?.step ?? 'overview';
    return step === 'overview' || step === 'method' ? 'choose' : step;
  });
  const orderIdle = useSlice('pay.order', (o) => (o?.phase ?? 'idle') === 'idle');
  const shown = view === 'pay' && orderIdle ? 'choose' : view;

  return (
    <div key={shown} className="sp-main star-stagger">
      {shown === 'choose' && <ChooseView />}
      {shown === 'pay' && <PayStage />}
      {shown === 'success' && <SuccessView />}
      {shown === 'manage' && <ManageView />}
      {shown !== 'choose' && shown !== 'pay' && shown !== 'success' && shown !== 'manage' && (
        <DeepStep step={shown} />
      )}
    </div>
  );
});

const StarAside = memo(function StarAside() {
  const buying = useSlice('pay.chooser', (c) => c?.buying ?? true);
  const premium = useSlice('pay.subscription', (s) => s?.premium ?? false);
  return buying || !premium ? <Receipt /> : <PassSummary />;
});

export const StarPage = memo(function StarPage() {
  const payments = useCapabilities().payments;
  const search = useSearch();
  const rawTab = new URLSearchParams(search).get('tab');
  const tab: StarTab =
    rawTab === 'tags' ? 'tags' : rawTab === 'style' ? 'style' : rawTab === 'gift' ? 'gift' : 'star';

  const onTabChange = useCallback((next: StarTab) => {
    navigate(
      next === 'tags'
        ? '/star?tab=tags'
        : next === 'style'
          ? '/star?tab=style'
          : next === 'gift'
            ? '/star?tab=gift'
            : '/star',
    );
  }, []);

  useEffect(() => {
    if (tab !== 'star' || !payments) return;
    if (!consumePendingOpen()) {
      void rpc('pay.open', { intent: null, plan: null, offer_id: null }).catch(() => {});
    }
    void rpc('ui.star_mount', { mounted: true }).catch(() => {});
    return () => {
      void rpc('ui.star_mount', { mounted: false }).catch(() => {});
      void rpc('pay.close').catch(() => {});
    };
  }, [tab, payments]);

  if (!payments) return null;

  return (
    <ProfileScope id="star-page">
      <div data-ui="page" data-page="star" className="sp-page">
        <div className="sp-wrap">
          <ProfileScope id="star-header">
            <StarHeader tab={tab} onTabChange={onTabChange} />
          </ProfileScope>
          {tab === 'style' ? (
            <ProfileStyleView onOpenShop={() => onTabChange('tags')} />
          ) : tab === 'tags' ? (
            <TagShopView onOpenStyle={() => onTabChange('style')} />
          ) : tab === 'gift' ? (
            <GiftBoxView />
          ) : (
            <div className="sp-layout">
              <StarMain />
              <div className="sp-aside-slot">
                <StarAside />
              </div>
            </div>
          )}
        </div>
      </div>
    </ProfileScope>
  );
});
