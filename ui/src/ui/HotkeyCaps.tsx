import { memo } from 'react';

const IS_MAC = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform);
const IS_WIN = typeof navigator !== 'undefined' && /Win/i.test(navigator.platform);

const KEY_LABELS: Record<string, string> = {
  Space: 'Space',
  Enter: 'Enter',
  Tab: 'Tab',
  Backspace: '⌫',
  Delete: 'Del',
  Insert: 'Ins',
  Home: 'Home',
  End: 'End',
  PageUp: 'PgUp',
  PageDown: 'PgDn',
  ArrowUp: '↑',
  ArrowDown: '↓',
  ArrowLeft: '←',
  ArrowRight: '→',
  Backquote: '`',
  Minus: '-',
  Equal: '=',
  BracketLeft: '[',
  BracketRight: ']',
  Backslash: '\\',
  Semicolon: ';',
  Quote: "'",
  Comma: ',',
  Period: '.',
  Slash: '/',
  Pause: 'Pause',
  ScrollLock: 'ScrLk',
  PrintScreen: 'PrtSc',
  NumpadAdd: 'Num +',
  NumpadSubtract: 'Num -',
  NumpadMultiply: 'Num *',
  NumpadDivide: 'Num /',
  NumpadDecimal: 'Num .',
  NumpadEnter: 'Num ↵',
};

export function superKeyName(): string {
  if (IS_MAC) return '⌘';
  if (IS_WIN) return 'Win';
  return 'Super';
}

function tokenLabel(token: string): string {
  if (token === 'Control') return IS_MAC ? '⌃' : 'Ctrl';
  if (token === 'Alt') return IS_MAC ? '⌥' : 'Alt';
  if (token === 'Shift') return IS_MAC ? '⇧' : 'Shift';
  if (token === 'Super') return superKeyName();
  if (token.startsWith('Key') && token.length === 4) return token.slice(3);
  if (token.startsWith('Digit') && token.length === 6) return token.slice(5);
  if (token.startsWith('Numpad') && token.length === 7 && /\d/.test(token[6] ?? '')) {
    return `Num ${token[6]}`;
  }
  return KEY_LABELS[token] ?? token;
}

export function acceleratorToLabels(value: string): string[] {
  return value.split('+').filter(Boolean).map(tokenLabel);
}

export const HotkeyCaps = memo(function HotkeyCaps({ value }: { value: string }) {
  const labels = acceleratorToLabels(value);
  return (
    <span className="hk-caps">
      {labels.map((label, idx) => (
        <kbd key={`${idx}-${label}`} data-ui="kbd" className="hk-cap">
          {label}
        </kbd>
      ))}
    </span>
  );
});
