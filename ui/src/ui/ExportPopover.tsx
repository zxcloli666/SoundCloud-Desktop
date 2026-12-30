import { memo, type RefObject, useCallback, useState } from 'react';
import { useSlice } from '../core';
import type { ExportEffects, ExportFormat } from '../core/gen/rpc';
import { useT } from '../i18n';
import { FolderInputIcon } from './Icons';
import { Menu } from './Menu';
import './ExportPopover.css';

const FORMATS: ReadonlyArray<ExportFormat> = ['m4a', 'mp3'];

export function useCurrentExportEffects(): ExportEffects | null {
  const rate = useSlice('player.now', (n) => n?.rate ?? 1);
  const pitch = useSlice('player.now', (n) => n?.pitch_effective ?? n?.pitch ?? 0);
  if (Math.abs(rate - 1) <= 0.005 && Math.abs(pitch) <= 0.05) return null;
  return { rate: Number(rate.toFixed(2)), pitch: Number(pitch.toFixed(2)) };
}

export function formatEffectsSummary(effects: ExportEffects): string {
  const parts: string[] = [];
  if (Math.abs(effects.rate - 1) > 0.005) parts.push(`${effects.rate.toFixed(2)}×`);
  if (Math.abs(effects.pitch) > 0.05) {
    const sign = effects.pitch > 0 ? '+' : '';
    parts.push(`${sign}${effects.pitch.toFixed(1)} st`);
  }
  return parts.join(' · ');
}

export const ExportEffectsToggle = memo(function ExportEffectsToggle({
  checked,
  onChange,
}: {
  checked: boolean;
  onChange: (next: boolean) => void;
}) {
  const t = useT();
  const effects = useCurrentExportEffects();
  if (!effects) return null;
  return (
    <label className="ui-exp-fx" data-ui="export-effects-toggle">
      <input
        type="checkbox"
        checked={checked}
        onChange={(e) => onChange(e.target.checked)}
        className="ui-exp-fx__box"
      />
      <span className="ui-exp-fx__txt">{t('exportApplyEffects')}</span>
      <span className="ui-exp-fx__val">{formatEffectsSummary(effects)}</span>
    </label>
  );
});

export const ExportPopover = memo(function ExportPopover({
  open,
  anchorRef,
  title,
  showFormat = true,
  onClose,
  onExport,
}: {
  open: boolean;
  anchorRef: RefObject<HTMLButtonElement | null>;
  title: string;
  showFormat?: boolean;
  onClose: () => void;
  onExport: (format: ExportFormat, effects?: ExportEffects) => void;
}) {
  const t = useT();
  const [format, setFormat] = useState<ExportFormat>('m4a');
  const [applyEffects, setApplyEffects] = useState(false);
  const currentEffects = useCurrentExportEffects();

  const submit = useCallback(() => {
    onClose();
    onExport(format, applyEffects && currentEffects ? currentEffects : undefined);
  }, [applyEffects, currentEffects, format, onClose, onExport]);

  if (!open) return null;

  return (
    <Menu
      open
      anchorRef={anchorRef}
      align="end"
      offset={8}
      width={276}
      ariaLabel={title}
      onClose={onClose}
      className="ui-exp-pop"
    >
      <div className="ui-exp-pop__head">{title}</div>
      {showFormat && (
        <div className="ui-save-fmt">
          <span className="ui-save-fmt__label">{t('saveFormat')}</span>
          <div className="ui-save-fmt__seg">
            {FORMATS.map((f) => (
              <button
                key={f}
                type="button"
                onClick={() => setFormat(f)}
                className={format === f ? 'ui-save-fmt__btn is-active' : 'ui-save-fmt__btn'}
              >
                {f}
              </button>
            ))}
          </div>
        </div>
      )}
      <ExportEffectsToggle checked={applyEffects} onChange={setApplyEffects} />
      <button type="button" className="ui-exp-pop__go" onClick={submit}>
        <FolderInputIcon size={14} />
        <span>{t('saveExportTitle')}</span>
      </button>
    </Menu>
  );
});
