import { memo, useState } from 'react';
import { useT } from '../../i18n';
import { CloseIcon } from '../../ui';
import {
  applyBuiltInPreset,
  applyCustomPreset,
  BUILT_IN_PRESETS,
  type BuiltInPresetId,
  isDraftDefault,
  type WavePreset,
  type WaveTuningDraft,
} from './types';

type WavePresetBarProps = {
  draft: WaveTuningDraft;
  customPresets: ReadonlyArray<WavePreset>;
  onChange: (updater: (prev: WaveTuningDraft) => WaveTuningDraft) => void;
  onSavePreset: (name: string) => void;
  onDeletePreset: (id: string) => void;
};

export const WavePresetBar = memo(function WavePresetBar({
  draft,
  customPresets,
  onChange,
  onSavePreset,
  onDeletePreset,
}: WavePresetBarProps) {
  const t = useT();
  const [saving, setSaving] = useState(false);
  const [presetName, setPresetName] = useState('');

  const activePreset = draft.active_preset ?? (isDraftDefault(draft) ? 'default' : null);

  const submitPreset = () => {
    const trimmed = presetName.trim();
    if (!trimmed) {
      setSaving(false);
      return;
    }
    onSavePreset(trimmed);
    setPresetName('');
    setSaving(false);
  };

  return (
    <div className="wc-presets" role="group" aria-label={t('wavePresetDefault')}>
      {BUILT_IN_PRESETS.map((preset) => {
        const active = activePreset === preset.id;
        return (
          <button
            key={preset.id}
            type="button"
            className={active ? 'wc-preset is-active' : 'wc-preset'}
            onClick={() =>
              onChange((prev) => applyBuiltInPreset(prev, preset.id as BuiltInPresetId))
            }
          >
            {t(preset.labelKey)}
          </button>
        );
      })}

      {customPresets.map((preset) => {
        const active = activePreset === preset.id;
        return (
          <span
            key={preset.id}
            className={
              active ? 'wc-preset wc-preset--custom is-active' : 'wc-preset wc-preset--custom'
            }
          >
            <button
              type="button"
              className="wc-preset__pick"
              onClick={() => onChange(() => applyCustomPreset(preset))}
            >
              {preset.name}
            </button>
            <button
              type="button"
              className="wc-preset__del"
              aria-label={t('wavePresetDelete')}
              title={t('wavePresetDelete')}
              onClick={() => onDeletePreset(preset.id)}
            >
              <CloseIcon size={10} />
            </button>
          </span>
        );
      })}

      {saving ? (
        <form
          className="wc-preset-form"
          onSubmit={(e) => {
            e.preventDefault();
            submitPreset();
          }}
        >
          <input
            type="text"
            autoFocus
            maxLength={28}
            value={presetName}
            onChange={(e) => setPresetName(e.target.value)}
            onBlur={submitPreset}
            onKeyDown={(e) => {
              if (e.key === 'Escape') {
                e.stopPropagation();
                setPresetName('');
                setSaving(false);
              }
            }}
            placeholder={t('wavePresetNamePlaceholder')}
            className="wc-preset-input"
          />
        </form>
      ) : (
        <button type="button" className="wc-preset wc-preset--add" onClick={() => setSaving(true)}>
          + {t('wavePresetSave')}
        </button>
      )}
    </div>
  );
});
