import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { Scheme } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { SettingsRow } from '../primitives';

const CHOICES: ReadonlyArray<{ id: Scheme; labelKey: MessageKey }> = [
  { id: 'dark', labelKey: 'stSchemeDark' },
  { id: 'white', labelKey: 'stSchemeWhite' },
  { id: 'system', labelKey: 'stSchemeSystem' },
];

function MiniWindow({ scheme, className = '' }: { scheme: 'dark' | 'white'; className?: string }) {
  return (
    <div data-scheme={scheme} className={`ap-mini-win ${className}`}>
      <div className="ap-mini-win__side">
        <div className="ap-mini-bar ap-mini-bar--accent" />
        <div className="ap-mini-bar" />
        <div className="ap-mini-bar" style={{ width: '66%' }} />
      </div>
      <div className="ap-mini-win__main">
        <div className="ap-mini-bar ap-mini-bar--title" />
        <div className="ap-mini-card" />
        <div className="ap-mini-bar" style={{ width: '74%' }} />
      </div>
    </div>
  );
}

export const SchemePicker = memo(function SchemePicker() {
  const t = useT();
  const scheme = useSlice('settings.desktop', (s) => s?.scheme ?? 'dark');
  const locked = useSlice('themes.look', (l) => Boolean(l?.from_theme));

  return (
    <SettingsRow title={t('stScheme')} stacked>
      <div className={locked ? 'ap-scheme-grid is-locked' : 'ap-scheme-grid'}>
        {CHOICES.map((opt) => (
          <button
            key={opt.id}
            type="button"
            data-ui="segment"
            data-active={scheme === opt.id ? 'true' : 'false'}
            aria-pressed={scheme === opt.id}
            disabled={locked}
            onClick={() => void rpc('settings.desktop_patch', { scheme: opt.id }).catch(() => {})}
            className="set-tile"
          >
            <span className="set-tile-art ap-scheme-art">
              {opt.id === 'system' ? (
                <>
                  <MiniWindow scheme="dark" className="ap-mini-win--left" />
                  <MiniWindow scheme="white" className="ap-mini-win--right" />
                </>
              ) : (
                <MiniWindow scheme={opt.id} />
              )}
            </span>
            <span className="set-tile-label" style={{ textAlign: 'center' }}>
              {t(opt.labelKey)}
            </span>
          </button>
        ))}
      </div>
    </SettingsRow>
  );
});
