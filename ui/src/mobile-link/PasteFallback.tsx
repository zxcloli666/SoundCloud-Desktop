import { memo, useId, useState } from 'react';
import { useT } from '../i18n';
import { ChevronRightIcon } from '../ui';

export const PasteFallback = memo(function PasteFallback({
  invalid,
  onApply,
  onEdit,
}: {
  invalid: boolean;
  onApply: (text: string) => Promise<void>;
  onEdit: () => void;
}) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const [text, setText] = useState('');
  const [busy, setBusy] = useState(false);
  const panel = useId();

  const apply = async () => {
    if (!text.trim() || busy) return;
    setBusy(true);
    await onApply(text);
    setBusy(false);
  };

  return (
    <div data-ui="mobile-link-paste" className="ml-paste">
      <button
        type="button"
        aria-expanded={open}
        aria-controls={panel}
        onClick={() => setOpen((v) => !v)}
        className="ml-paste__toggle"
      >
        <span className={open ? 'ml-paste__chev is-open' : 'ml-paste__chev'}>
          <ChevronRightIcon size={12} />
        </span>
        {t('mlPasteToggle')}
      </button>
      {open && (
        <form
          id={panel}
          className="ml-paste__form"
          onSubmit={(e) => {
            e.preventDefault();
            void apply();
          }}
        >
          <div className="ml-paste__row">
            <input
              value={text}
              onChange={(e) => {
                setText(e.target.value);
                onEdit();
              }}
              aria-label={t('mlPasteToggle')}
              aria-invalid={invalid}
              placeholder="sc://auth?code=...&state=..."
              spellCheck={false}
              autoComplete="off"
              className="ml-paste__input"
            />
            <button type="submit" disabled={!text.trim() || busy} className="ml-btn-quiet">
              {t('mlPasteApply')}
            </button>
          </div>
          {invalid && (
            <p role="alert" className="ml-paste__err">
              {t('mlPasteInvalid')}
            </p>
          )}
        </form>
      )}
    </div>
  );
});
