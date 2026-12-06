import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { CloseIcon } from '../ui';
import { sbpFailureKey } from './format';
import { QrBox } from './QrMatrix';
import { StarBtn, StarTitle } from './StarPrimitives';
import { StarDone } from './StarWidgets';
import { TimeRing } from './TimeRing';

export const SbpPane = memo(function SbpPane() {
  const t = useT();
  const view = useSlice('pay.sbp_link', (s) => s);
  const canOnce = useSlice('pay.chooser', (c) => c?.can_once ?? false);
  const phase = view?.phase ?? 'idle';

  if (phase === 'refused' || phase === 'idle') return null;

  if (phase === 'linked') {
    return (
      <ProfileScope id="star-sbp">
        <div data-ui="star-sbp-link" data-stage="linked">
          <StarTitle>{t('spBindSbpTitle')}</StarTitle>
          <StarDone>{t('spBindSbpLinked')}</StarDone>
        </div>
      </ProfileScope>
    );
  }

  const method = view?.method ?? 'sbp';
  const trial = view?.trial ?? false;
  const forCheckout = view?.for_checkout ?? false;
  const failure = view?.failure ?? null;
  const restart = () => {
    void rpc('pay.sbp_link_start', { method, trial, for_checkout: forCheckout }).catch(() => {});
  };
  const relink = () => void rpc('pay.sbp_link_relink').catch(() => {});
  const onBack = () => void rpc('pay.sbp_link_cancel').catch(() => {});
  const onOnce = () => void rpc('pay.checkout_once').catch(() => {});
  const showOnce = forCheckout && canOnce;

  return (
    <ProfileScope id="star-sbp">
      <div data-ui="star-sbp-link" data-stage={phase} className="sp-sbp">
        {(phase === 'starting' || phase === 'waiting') && (
          <QrBox
            matrix={phase === 'waiting' ? view?.qr_matrix : null}
            png={phase === 'waiting' ? view?.qr_png : null}
            size={168}
          />
        )}
        <div className="sp-sbp__body">
          <div className="sp-sbp__head">
            <h2 className="sp-title">{t('spBindSbpTitle')}</h2>
            {phase === 'waiting' && view?.expires_at && <TimeRing until={view.expires_at} />}
          </div>

          {phase === 'failed' && failure ? (
            <div className="sp-sbp-problem">
              <span className="sp-bad-dot sp-bad-dot--sm">
                <CloseIcon size={12} />
              </span>
              <p className="sp-sbp-problem__text">{t(sbpFailureKey(failure))}</p>
            </div>
          ) : phase === 'expired' ? (
            <div className="sp-sbp-problem">
              <span className="sp-bad-dot sp-bad-dot--sm">
                <CloseIcon size={12} />
              </span>
              <p className="sp-sbp-problem__text">{t('spBindSbpExpired')}</p>
            </div>
          ) : (
            <>
              <ol className="sp-sbp-steps">
                <li className="sp-sbp-steps__item">
                  <span className="sp-step-num">1</span>
                  {t('spBindSbpStep1')}
                </li>
                {forCheckout && (
                  <li className="sp-sbp-steps__item">
                    <span className="sp-step-num">2</span>
                    {t('spBindSbpStep2')}
                  </li>
                )}
              </ol>
              {view?.relinked && <p className="sp-sbp__note">{t('spBindSbpRelinkNote')}</p>}
              <p className="sp-sbp__help">{t('spBindSbpCameraHelp')}</p>
            </>
          )}

          <div className="sp-sbp__acts">
            {phase === 'failed' && failure === 'exists' ? (
              <>
                <StarBtn tone="primary" onClick={relink}>
                  {t('spBindRelink')}
                </StarBtn>
                {showOnce && <StarBtn onClick={onOnce}>{t('spBindPayOnce')}</StarBtn>}
              </>
            ) : phase === 'failed' && (failure === 'limit' || failure === 'unavailable') ? (
              <>
                <StarBtn onClick={onBack}>{t('spBack')}</StarBtn>
                {showOnce && <StarBtn onClick={onOnce}>{t('spBindPayOnce')}</StarBtn>}
              </>
            ) : phase === 'failed' || phase === 'expired' ? (
              <>
                <StarBtn tone="primary" onClick={restart}>
                  {t('spBindSbpShowAgain')}
                </StarBtn>
                {showOnce && <StarBtn onClick={onOnce}>{t('spBindPayOnce')}</StarBtn>}
              </>
            ) : (
              <>
                <StarBtn onClick={restart}>{t('spBindSbpShowAgain')}</StarBtn>
                {showOnce && <StarBtn onClick={onOnce}>{t('spBindPayOnce')}</StarBtn>}
                <StarBtn tone="quiet" onClick={onBack}>
                  {t('spCardCancel')}
                </StarBtn>
              </>
            )}
          </div>
        </div>
      </div>
    </ProfileScope>
  );
});
