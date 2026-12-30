import { Fragment, memo, type ReactNode } from 'react';
import { type MessageKey, useT } from '../i18n';
import { CloseIcon } from '../ui';
import { comboToCaps, type LocalHotkeyDef } from './localHotkeys';

const IS_MAC = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform);
const MOD = IS_MAC ? '⌘' : 'Ctrl';
const ALT = IS_MAC ? '⌥' : 'Alt';

export type FixedShortcut = {
  id: string;
  label: MessageKey;
  group: 'navigation' | 'panels';
  combos: ReadonlyArray<ReadonlyArray<string>>;
};

export const FIXED_SHORTCUTS: ReadonlyArray<FixedShortcut> = [
  { id: 'searchMod', label: 'kbSearch', group: 'navigation', combos: [[MOD, 'K']] },
  { id: 'find', label: 'kbFindInPlaylist', group: 'navigation', combos: [[MOD, 'F']] },
  { id: 'fullscreen', label: 'kbFullscreen', group: 'panels', combos: [['F11']] },
  { id: 'zoomIn', label: 'kbZoomIn', group: 'panels', combos: [[MOD, '+']] },
  { id: 'zoomOut', label: 'kbZoomOut', group: 'panels', combos: [[MOD, '-']] },
  { id: 'zoomReset', label: 'kbZoomReset', group: 'panels', combos: [[MOD, '0']] },
  { id: 'safeCss', label: 'kbSafeCss', group: 'panels', combos: [[MOD, ALT, 'Shift', 'C']] },
  { id: 'shortcuts', label: 'kbShortcuts', group: 'panels', combos: [[MOD, '/']] },
  { id: 'close', label: 'kbCloseOverlay', group: 'panels', combos: [['Esc']] },
];

export function matchesShortcutRow(query: string, label: string, keysText: string): boolean {
  if (!query) return true;
  return label.toLowerCase().includes(query) || keysText.toLowerCase().includes(query);
}

export const ShortcutCard = memo(function ShortcutCard({
  title,
  icon,
  accent = false,
  wide = false,
  action,
  count,
  children,
}: {
  title: string;
  icon: ReactNode;
  accent?: boolean;
  wide?: boolean;
  action?: ReactNode;
  count: number;
  children: ReactNode;
}) {
  return (
    <section className={wide ? 'kb-card kb-card--wide' : 'kb-card'}>
      <header className="kb-card__head">
        <div className="kb-card__lead">
          <span className={accent ? 'kb-card__icon kb-card__icon--accent' : 'kb-card__icon'}>
            {icon}
          </span>
          <h3 className="kb-card__title">{title}</h3>
          <span className="kb-card__count">{count}</span>
        </div>
        {action}
      </header>
      <div className={wide ? 'kb-list kb-list--cols' : 'kb-list'}>{children}</div>
    </section>
  );
});

export const FixedRowView = memo(function FixedRowView({
  label,
  combos,
}: {
  label: string;
  combos: ReadonlyArray<ReadonlyArray<string>>;
}) {
  return (
    <div className="kb-row">
      <span className="kb-row__label">{label}</span>
      <span className="kb-row__keys">
        {combos.map((combo, cIdx) => (
          <Fragment key={combo.join('+')}>
            {cIdx > 0 && (
              <span className="kb-or" aria-hidden="true">
                /
              </span>
            )}
            <span className="kb-combo">
              {combo.map((key) => (
                <kbd key={key} data-ui="kbd" className="kb-cap">
                  {key}
                </kbd>
              ))}
            </span>
          </Fragment>
        ))}
      </span>
    </div>
  );
});

export const EditableRowView = memo(function EditableRowView({
  def,
  label,
  combo,
  recording,
  disabled,
  onStartRecord,
  onClear,
}: {
  def: LocalHotkeyDef;
  label: string;
  combo: string;
  recording: boolean;
  disabled: boolean;
  onStartRecord: (id: string) => void;
  onClear: (id: string) => void;
}) {
  const t = useT();
  const caps = comboToCaps(combo);
  return (
    <div className={disabled ? 'kb-row is-disabled' : 'kb-row'}>
      <span className="kb-row__label">{label}</span>
      <span className="kb-row__keys">
        <button
          type="button"
          className={recording ? 'kb-bind-btn is-recording' : 'kb-bind-btn'}
          disabled={disabled}
          onClick={() => onStartRecord(def.id)}
        >
          {recording ? (
            <span className="kb-bind-btn__rec">{t('kbPressKey')}</span>
          ) : caps.length > 0 ? (
            <span className="kb-combo">
              {caps.map((key) => (
                <kbd key={key} data-ui="kbd" className="kb-cap">
                  {key}
                </kbd>
              ))}
            </span>
          ) : (
            <span className="kb-bind-btn__unset">{t('kbUnbound')}</span>
          )}
        </button>
        {!disabled && combo && !recording && (
          <button
            type="button"
            className="kb-unbind-btn"
            aria-label={t('clear')}
            title={t('clear')}
            onClick={() => onClear(def.id)}
          >
            <CloseIcon size={9} />
          </button>
        )}
      </span>
    </div>
  );
});
