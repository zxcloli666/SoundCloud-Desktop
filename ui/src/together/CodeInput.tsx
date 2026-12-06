import { memo, useRef, useState } from 'react';
import { useT } from '../i18n';
import { CODE_LENGTH, cleanCode } from './errors';

export const CodeInput = memo(function CodeInput({
  value,
  onChange,
  onPasteText,
  onSubmit,
  disabled,
  invalid,
}: {
  value: string;
  onChange: (value: string) => void;
  onPasteText?: (raw: string) => void;
  onSubmit: () => void;
  disabled?: boolean;
  invalid?: boolean;
}) {
  const t = useT();
  const inputRef = useRef<HTMLInputElement | null>(null);
  const [focused, setFocused] = useState(false);
  const caret = Math.min(value.length, CODE_LENGTH - 1);

  return (
    <div className="tg-code-input" onClick={() => inputRef.current?.focus()}>
      <input
        ref={inputRef}
        value={value}
        disabled={disabled}
        autoComplete="off"
        spellCheck={false}
        aria-label={t('tgCodeLabel')}
        onFocus={() => setFocused(true)}
        onBlur={() => setFocused(false)}
        onChange={(e) => onChange(cleanCode(e.target.value))}
        onPaste={(e) => {
          const raw = e.clipboardData.getData('text');
          if (!raw || !onPasteText) return;
          e.preventDefault();
          onPasteText(raw);
        }}
        onKeyDown={(e) => {
          if (e.key === 'Enter' && value.length === CODE_LENGTH) onSubmit();
        }}
        className="tg-code-input__native"
      />
      <div className="tg-code-input__cells" aria-hidden="true">
        {Array.from({ length: CODE_LENGTH }, (_, i) => {
          const char = value[i] ?? '';
          const active = focused && i === caret && value.length < CODE_LENGTH;
          const cls = [
            'tg-code-input__cell',
            invalid ? 'is-invalid' : '',
            active ? 'is-active' : '',
            char ? 'is-filled' : '',
          ]
            .filter(Boolean)
            .join(' ');
          return (
            <div key={i} className={cls}>
              {char || (active ? <span className="tg-code-input__caret" /> : '')}
            </div>
          );
        })}
      </div>
    </div>
  );
});
