import { memo, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { codeErrorKey, methodTitleKey } from './format';
import { isPlainPartnerDraft, parsePartnerSlug, partnerErrorKey } from './partner';
import { StarBtn, StarTitle } from './StarPrimitives';
import { StarDone } from './StarWidgets';

const CELLS = [0, 1, 2, 3];

export const RedeemStep = memo(function RedeemStep() {
  const t = useT();
  const inputRef = useRef<HTMLInputElement>(null);
  const raw = useSlice('pay.redeem', (r) => r?.raw ?? '');
  const kind = useSlice('pay.redeem', (r) => r?.kind ?? 'star');
  const body = useSlice('pay.redeem', (r) => r?.body ?? '');
  const valid = useSlice('pay.redeem', (r) => r?.valid ?? false);
  const submitting = useSlice('pay.redeem', (r) => r?.submitting ?? false);
  const error = useSlice('pay.redeem', (r) => r?.error ?? null);
  const premium = useSlice('pay.subscription', (s) => s?.premium ?? false);
  const renewal = useSlice('pay.subscription', (s) => s?.renewal ?? null);

  const [draft, setDraft] = useState(raw);
  const [partnerBusy, setPartnerBusy] = useState(false);
  const [partnerError, setPartnerError] = useState<string | null>(null);
  const [partnerDone, setPartnerDone] = useState<string | null>(null);

  const partnerSlug = valid ? null : parsePartnerSlug(draft);
  const plainMode = !valid && isPlainPartnerDraft(draft);
  const groupCount = kind === 'join' ? 3 : 4;
  const bodyLen = kind === 'join' ? 12 : 16;
  const busy = submitting || partnerBusy;
  const canSubmit = (valid || partnerSlug != null) && !busy;

  const updateInput = (next: string) => {
    setDraft(next);
    setPartnerError(null);
    setPartnerDone(null);
    void rpc('pay.redeem_input', { raw: next }).catch(() => {});
  };

  const paste = async () => {
    try {
      const text = await navigator.clipboard.readText();
      updateInput(text);
      inputRef.current?.focus();
    } catch {}
  };

  const submit = async () => {
    if (!canSubmit) return;
    if (valid) {
      void rpc('pay.redeem_submit', { code: null }).catch(() => {});
      return;
    }
    if (!partnerSlug) return;
    setPartnerBusy(true);
    setPartnerError(null);
    setPartnerDone(null);
    try {
      const res = await rpc('pay.attach_partner', {
        slug: partnerSlug,
        choice: null,
        via: 'manual_code',
      });
      if (res.ok) {
        setDraft('');
        void rpc('pay.redeem_input', { raw: '' }).catch(() => {});
        const name = res.partner.attribution?.partner_name;
        setPartnerDone(
          res.staged
            ? t('spPartnerCodeStaged')
            : name
              ? t('spPartnerCodeApplied', { name })
              : t('spPartnerCodeAppliedPlain'),
        );
      } else {
        setPartnerError(t(partnerErrorKey(res.error)));
      }
    } catch {
      setPartnerError(t('spPartnerErrGeneric'));
    } finally {
      setPartnerBusy(false);
    }
  };

  return (
    <ProfileScope id="star-redeem">
      <form
        data-ui="star-redeem"
        onSubmit={(event) => {
          event.preventDefault();
          void submit();
        }}
      >
        <StarTitle sub={t('spPartnerRedeemHint')}>{t('spRedeemTitle')}</StarTitle>
        {plainMode ? (
          <input
            aria-label={t('spRedeemLabel')}
            ref={inputRef}
            type="text"
            value={draft}
            onChange={(e) => updateInput(e.target.value)}
            spellCheck={false}
            autoFocus
            maxLength={32}
            className="sp-redeem-plain"
          />
        ) : (
          <div className="sp-redeem-box">
            <input
              aria-label={t('spRedeemLabel')}
              ref={inputRef}
              type="text"
              value={draft}
              onChange={(e) => updateInput(e.target.value)}
              spellCheck={false}
              autoCapitalize="characters"
              autoFocus
              className="sp-redeem-box__input"
            />
            <div className="sp-redeem-cells">
              <span className="sp-redeem-prefix">{kind === 'join' ? 'JOIN' : 'STAR'}</span>
              {Array.from({ length: groupCount }, (_, g) => (
                <div key={g} className="sp-redeem-group">
                  {CELLS.map((c) => {
                    const idx = g * 4 + c;
                    const ch = body[idx];
                    const active = idx === body.length && body.length < bodyLen;
                    return (
                      <div
                        key={c}
                        className={`sp-redeem-cell${active ? ' is-active' : ''}${ch ? ' is-filled' : ''}`}
                      >
                        {ch ?? '·'}
                      </div>
                    );
                  })}
                </div>
              ))}
            </div>
          </div>
        )}
        {kind === 'join' && renewal && (
          <div data-ui="star-join-renew-note" className="sp-join-note">
            {renewal.method === 'stars'
              ? t('spJoinCancelRenewal', { method: t(methodTitleKey(renewal.method)) })
              : t('spJoinPauseRenewal')}
          </div>
        )}
        {error && <div className="sp-redeem-err">{t(codeErrorKey(error))}</div>}
        {partnerError && <div className="sp-redeem-err">{partnerError}</div>}
        {partnerDone && (
          <div className="sp-redeem-ok star-in">
            <StarDone>{partnerDone}</StarDone>
            {!premium && (
              <StarBtn
                size="sm"
                tone="ghost"
                onClick={() => void rpc('pay.set_step', { step: 'overview' }).catch(() => {})}
              >
                {t('spContinue')}
              </StarBtn>
            )}
          </div>
        )}
        <div className="sp-redeem-acts">
          <StarBtn tone="primary" size="lg" act="redeem-activate" submit disabled={!canSubmit}>
            {partnerBusy
              ? t('spPartnerCodeApplying')
              : submitting
                ? t('spRedeemActivating')
                : partnerSlug != null
                  ? t('spPartnerCodeApply')
                  : t('spRedeemActivate')}
          </StarBtn>
          <StarBtn tone="quiet" onClick={() => void paste()}>
            {t('spRedeemPaste')}
          </StarBtn>
        </div>
      </form>
    </ProfileScope>
  );
});
