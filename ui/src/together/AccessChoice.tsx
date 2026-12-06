import { type KeyboardEvent, memo, useRef } from 'react';
import type { RoomAccess } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { CheckIcon, GlobeIcon, LockIcon } from '../ui';

const OPTIONS: ReadonlyArray<{
  value: RoomAccess;
  title: MessageKey;
  hint: MessageKey;
}> = [
  { value: 'private', title: 'tgAccessPrivate', hint: 'tgAccessPrivateHint' },
  { value: 'public', title: 'tgAccessPublic', hint: 'tgAccessPublicHint' },
];

const MOVES = new Set(['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown']);

export const AccessChoice = memo(function AccessChoice({
  value,
  onChange,
  disabled,
}: {
  value: RoomAccess;
  onChange: (value: RoomAccess) => void;
  disabled?: boolean;
}) {
  const t = useT();
  const cards = useRef<(HTMLButtonElement | null)[]>([]);

  const move = (event: KeyboardEvent<HTMLDivElement>) => {
    if (!MOVES.has(event.key)) return;
    event.preventDefault();
    event.stopPropagation();
    const nextIdx = OPTIONS.findIndex((o) => o.value !== value);
    const next = OPTIONS[nextIdx];
    if (!next) return;
    onChange(next.value);
    cards.current[nextIdx]?.focus();
  };

  return (
    <div role="radiogroup" aria-label={t('tgAccessLabel')} onKeyDown={move} className="tg-access">
      {OPTIONS.map((option, index) => {
        const selected = option.value === value;
        return (
          <button
            key={option.value}
            ref={(node) => {
              cards.current[index] = node;
            }}
            type="button"
            role="radio"
            aria-checked={selected}
            tabIndex={selected ? 0 : -1}
            disabled={disabled}
            onClick={() => onChange(option.value)}
            className={selected ? 'tg-access__card is-selected' : 'tg-access__card'}
          >
            <span className="tg-access__top">
              <span className="tg-access__icon-wrap">
                {selected && <span className="tg-access__pulse" aria-hidden="true" />}
                <span className="tg-access__icon">
                  {option.value === 'public' ? <GlobeIcon size={15} /> : <LockIcon size={15} />}
                </span>
              </span>
              <span className="tg-access__check" aria-hidden="true">
                <CheckIcon size={10} />
              </span>
            </span>
            <span className="tg-access__title">{t(option.title)}</span>
            <span className="tg-access__hint">{t(option.hint)}</span>
          </button>
        );
      })}
    </div>
  );
});
