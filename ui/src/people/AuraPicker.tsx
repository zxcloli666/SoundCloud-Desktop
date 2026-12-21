import { memo } from 'react';
import { rpc } from '../core';
import type { AuraPalette } from '../core/gen/rpc';
import { useT } from '../i18n';
import { SparklesIcon } from '../ui';
import './AuraPicker.css';

export const AuraPicker = memo(function AuraPicker({
  activeId,
  customHex,
  presets,
}: {
  activeId: string;
  customHex: string;
  presets: ReadonlyArray<AuraPalette>;
}) {
  const t = useT();
  if (presets.length === 0) return null;

  return (
    <div className="usr-aura">
      <span className="usr-aura__label">
        <SparklesIcon size={11} />
        <span>{t('usrAuraTitle')}</span>
      </span>
      <div className="usr-aura__swatches">
        {presets.map((preset) => {
          const active = preset.id === activeId;
          return (
            <button
              key={preset.id}
              type="button"
              title={preset.id}
              aria-label={preset.id}
              aria-pressed={active}
              onClick={() =>
                void rpc('ui.user_set_aura', { aura_id: preset.id, custom_hex: null }).catch(
                  () => {},
                )
              }
              className="usr-aura__dot"
              style={{
                background: `conic-gradient(from 0deg, ${preset.orbs[0]}, ${preset.orbs[1]}, ${preset.orbs[2]}, ${preset.orbs[0]})`,
                boxShadow: active
                  ? `0 0 0 2px rgb(var(--ink) / 0.9), 0 0 12px ${preset.orbs[0]}88`
                  : 'inset 0 0 0 1px rgb(var(--ink) / 0.16)',
              }}
            />
          );
        })}
        <label
          className="usr-aura__custom"
          title={t('usrAuraCustom')}
          style={{
            boxShadow:
              activeId === 'custom'
                ? `0 0 0 2px rgb(var(--ink) / 0.9), 0 0 12px ${customHex}88`
                : 'inset 0 0 0 1px rgb(var(--ink) / 0.16)',
          }}
        >
          <input
            type="color"
            value={customHex}
            onChange={(e) =>
              void rpc('ui.user_set_aura', { aura_id: 'custom', custom_hex: e.target.value }).catch(
                () => {},
              )
            }
            className="usr-aura__input"
          />
          <SparklesIcon size={12} />
        </label>
      </div>
    </div>
  );
});
