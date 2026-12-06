import { type KeyboardEvent, memo, type ReactNode, useEffect, useRef, useState } from 'react';
import type { PayCardField, PayCardLinkPhase } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { LockIcon } from '../ui';
import {
  brandOf,
  type CardBrand,
  type CardFields,
  cvvLength,
  EMPTY_CARD,
  formatCardCvv,
  formatCardExpiry,
  formatCardNumber,
} from './cardFormat';
import { AccentSpinner, StarBtn } from './StarPrimitives';

const BRAND_NAME: Record<CardBrand, string> = {
  mir: 'MIR',
  visa: 'VISA',
  mc: 'MASTERCARD',
  amex: 'AMEX',
  unionpay: 'UNIONPAY',
};

const FIELD_LABEL: Record<PayCardField, MessageKey> = {
  number: 'spCardFieldNumber',
  expiry: 'spCardFieldExpiry',
  cvv: 'spCardFieldCvv',
};

const FORWARD = new Set(['ArrowRight', 'ArrowDown']);
const BACKWARD = new Set(['ArrowLeft', 'ArrowUp']);

function hopStep(event: KeyboardEvent<HTMLInputElement>): number {
  if (event.shiftKey || event.altKey || event.metaKey || event.ctrlKey) return 0;
  const { selectionStart, selectionEnd, value } = event.currentTarget;
  if (selectionStart !== selectionEnd) return 0;
  if (FORWARD.has(event.key) && selectionEnd === value.length) return 1;
  if (BACKWARD.has(event.key) && selectionStart === 0) return -1;
  return 0;
}

export const CardFace = memo(function CardFace({
  number = '',
  expiry = '',
  sealed = false,
  busy = false,
}: {
  number?: string;
  expiry?: string;
  sealed?: boolean;
  busy?: boolean;
}) {
  const brand = brandOf(number);
  const formatted = formatCardNumber(number);
  return (
    <div data-scheme="dark" data-ui="star-card-face" className="sp-card-face">
      <div className="sp-card-face__top">
        <span className="sp-card-face__chip" />
        <span className="sp-card-face__brand">{brand ? BRAND_NAME[brand] : ''}</span>
      </div>
      <div className={formatted ? 'sp-card-face__num' : 'sp-card-face__num is-empty'}>
        {formatted || '•••• •••• •••• ••••'}
      </div>
      <div className="sp-card-face__bot">
        <span>{sealed && <LockIcon size={14} />}</span>
        <span>{expiry || 'MM/YY'}</span>
      </div>
      {busy && (
        <div className="sp-card-face__busy">
          <AccentSpinner />
        </div>
      )}
    </div>
  );
});

const Field = memo(function Field({
  name,
  bad,
  children,
}: {
  name: PayCardField;
  bad: boolean;
  children: ReactNode;
}) {
  const t = useT();
  return (
    <label className="sp-field">
      <span className={bad ? 'sp-field__label is-bad' : 'sp-field__label'}>
        {t(FIELD_LABEL[name])}
      </span>
      {children}
    </label>
  );
});

export const CardForm = memo(function CardForm({
  phase,
  amount,
  invalid,
  onSubmit,
  onCancel,
}: {
  phase: PayCardLinkPhase;
  amount: string | null;
  invalid: PayCardField[];
  onSubmit: (card: CardFields) => Promise<void>;
  onCancel: () => void;
}) {
  const t = useT();
  const [fields, setFields] = useState<CardFields>(EMPTY_CARD);
  const [flagged, setFlagged] = useState<PayCardField[]>(invalid);
  const [submitting, setSubmitting] = useState(false);
  const invalidRef = useRef<PayCardField[]>(invalid);
  const mountedRef = useRef(true);
  const inputs = useRef<(HTMLInputElement | null)[]>([]);

  invalidRef.current = invalid;

  useEffect(() => {
    setFlagged(invalid);
  }, [invalid]);

  useEffect(() => {
    if (phase !== 'form') setFields(EMPTY_CARD);
  }, [phase]);

  useEffect(
    () => () => {
      mountedRef.current = false;
      setFields(EMPTY_CARD);
    },
    [],
  );

  const setField = (name: PayCardField, value: string) => {
    setFields((now) => ({ ...now, [name]: value }));
    setFlagged((now) => now.filter((f) => f !== name));
  };

  const hop = (at: number) => (event: KeyboardEvent<HTMLInputElement>) => {
    const step = hopStep(event);
    const target = step ? inputs.current[at + step] : null;
    if (!target) return;
    event.preventDefault();
    target.focus();
    const caret = step > 0 ? 0 : target.value.length;
    target.setSelectionRange(caret, caret);
  };

  const send = async () => {
    if (submitting) return;
    const payload: CardFields = {
      number: fields.number,
      expiry: fields.expiry,
      cvv: fields.cvv,
    };
    setSubmitting(true);
    try {
      await onSubmit(payload);
    } finally {
      if (mountedRef.current) {
        setSubmitting(false);
        if (invalidRef.current.length > 0) setFlagged(invalidRef.current);
      }
    }
  };

  const common = {
    autoComplete: 'off',
    autoCorrect: 'off',
    spellCheck: false,
    'data-lpignore': 'true',
    'data-1p-ignore': 'true',
  } as const;

  return (
    <form
      className="sp-card-form"
      onSubmit={(e) => {
        e.preventDefault();
        void send();
      }}
    >
      <div className="sp-card-form__visual">
        <CardFace number={fields.number} expiry={fields.expiry} />
      </div>
      <div className="sp-card-form__grid">
        <div className="sp-card-form__full">
          <Field name="number" bad={flagged.includes('number')}>
            <input
              {...common}
              ref={(el) => {
                inputs.current[0] = el;
              }}
              onKeyDown={hop(0)}
              className={flagged.includes('number') ? 'sp-card-input is-bad' : 'sp-card-input'}
              inputMode="numeric"
              placeholder="0000 0000 0000 0000"
              value={fields.number}
              onChange={(e) => setField('number', formatCardNumber(e.target.value))}
            />
          </Field>
        </div>
        <Field name="expiry" bad={flagged.includes('expiry')}>
          <input
            {...common}
            ref={(el) => {
              inputs.current[1] = el;
            }}
            onKeyDown={hop(1)}
            className={flagged.includes('expiry') ? 'sp-card-input is-bad' : 'sp-card-input'}
            inputMode="numeric"
            placeholder="MM/YY"
            value={fields.expiry}
            onChange={(e) => setField('expiry', formatCardExpiry(e.target.value, fields.expiry))}
          />
        </Field>
        <Field name="cvv" bad={flagged.includes('cvv')}>
          <input
            {...common}
            type="password"
            ref={(el) => {
              inputs.current[2] = el;
            }}
            onKeyDown={hop(2)}
            className={flagged.includes('cvv') ? 'sp-card-input is-bad' : 'sp-card-input'}
            inputMode="numeric"
            maxLength={cvvLength(fields.number)}
            placeholder="•••"
            value={fields.cvv}
            onChange={(e) => setField('cvv', formatCardCvv(e.target.value, fields.number))}
          />
        </Field>
        <div className="sp-card-form__acts">
          <StarBtn tone="primary" size="lg" submit act="card-submit" disabled={submitting}>
            {amount ? `${t('spBindLinkPay')} · ${amount}` : t('spBindLink')}
          </StarBtn>
          <StarBtn tone="quiet" onClick={onCancel}>
            {t('spCardCancel')}
          </StarBtn>
        </div>
        <span className="sp-card-form__secure">
          <LockIcon size={12} />
          {t('spCardSecure')}
        </span>
      </div>
    </form>
  );
});
