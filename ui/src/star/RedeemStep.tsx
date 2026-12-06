import { memo, useRef } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { codeErrorKey } from './format';
import { StarBtn, StarTitle } from './StarPrimitives';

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

  const groupCount = kind === 'join' ? 3 : 4;
  const bodyLen = kind === 'join' ? 12 : 16;

  const paste = async () => {
    try {
      const text = await navigator.clipboard.readText();
      void rpc('pay.redeem_input', { raw: text }).catch(() => {});
      inputRef.current?.focus();
    } catch {}
  };

  return (
    <ProfileScope id="star-redeem">
      <div data-ui="star-redeem">
        <StarTitle sub={t('spSharedJoinHint')}>{t('spRedeemTitle')}</StarTitle>
        <div className="sp-redeem-box">
          <input
            aria-label={t('spRedeemLabel')}
            ref={inputRef}
            type="text"
            value={raw}
            onChange={(e) => void rpc('pay.redeem_input', { raw: e.target.value }).catch(() => {})}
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
        {error && <div className="sp-redeem-err">{t(codeErrorKey(error))}</div>}
        <div className="sp-redeem-acts">
          <StarBtn
            tone="primary"
            size="lg"
            act="redeem-activate"
            disabled={!valid || submitting}
            onClick={() => void rpc('pay.redeem_submit', { code: null }).catch(() => {})}
          >
            {submitting ? t('spRedeemActivating') : t('spRedeemActivate')}
          </StarBtn>
          <StarBtn tone="quiet" onClick={() => void paste()}>
            {t('spRedeemPaste')}
          </StarBtn>
        </div>
      </div>
    </ProfileScope>
  );
});
