import { memo, useMemo } from 'react';
import { useT } from '../../i18n';
import { CloseIcon, Segmented, type SegmentedOption, SparklesIcon } from '../../ui';
import {
  MAX_VIBE_LEN,
  VIBE_CHIPS,
  type VibeStatus,
  type WaveTuningDraft,
  type WaveVocals,
} from './types';
import { WaveSlider } from './WaveSlider';

type WaveTabSoundProps = {
  draft: WaveTuningDraft;
  vibeStatus: VibeStatus;
  onChange: (updater: (prev: WaveTuningDraft) => WaveTuningDraft) => void;
};

export const WaveTabSound = memo(function WaveTabSound({
  draft,
  vibeStatus,
  onChange,
}: WaveTabSoundProps) {
  const t = useT();

  const vocalOptions = useMemo<ReadonlyArray<SegmentedOption<WaveVocals>>>(
    () => [
      { value: 'all', label: t('waveVocalsAll') },
      { value: 'vocal', label: t('waveVocalsVocal') },
      { value: 'instrumental', label: t('waveVocalsInstrumental') },
    ],
    [t],
  );

  const energyPct = Math.round(draft.energy * 100);
  const moodPct = Math.round(draft.mood * 100);
  const balance = t('wavePopBalance');
  const pickTri = (pct: number, low: string, high: string) =>
    pct <= 35 ? low : pct >= 65 ? high : balance;

  const trimmedVibe = draft.vibe.trim();

  return (
    <div className="wc-tab-pane">
      <div className="wc-group">
        <span className="wc-label">{t('waveVibeLabel')}</span>
        <div className="wc-vibe-box">
          <SparklesIcon size={13} />
          <input
            type="text"
            value={draft.vibe}
            maxLength={MAX_VIBE_LEN}
            onChange={(e) =>
              onChange((prev) => ({
                ...prev,
                vibe: e.target.value.slice(0, MAX_VIBE_LEN),
                active_preset: null,
              }))
            }
            placeholder={t('waveVibePlaceholder')}
            className="wc-vibe-input"
            aria-label={t('waveVibeLabel')}
          />
          {draft.vibe.length > 0 && (
            <button
              type="button"
              className="wc-vibe-clear"
              aria-label={t('clear')}
              onClick={() => onChange((prev) => ({ ...prev, vibe: '', active_preset: null }))}
            >
              <CloseIcon size={11} />
            </button>
          )}
        </div>

        {vibeStatus === 'preparing' && trimmedVibe.length > 0 && (
          <span className="wc-vibe-status">{t('waveVibePreparing')}</span>
        )}
        {vibeStatus === 'unavailable' && trimmedVibe.length > 0 && (
          <span className="wc-vibe-status wc-vibe-status--warn">{t('waveVibeUnavailable')}</span>
        )}

        <div className="wc-vibe-chips" role="group" aria-label={t('waveVibeLabel')}>
          {VIBE_CHIPS.map((chip) => {
            const active = trimmedVibe.toLowerCase() === chip.prompt.toLowerCase();
            return (
              <button
                key={chip.id}
                type="button"
                className={active ? 'wc-preset is-active' : 'wc-preset'}
                onClick={() =>
                  onChange((prev) => ({
                    ...prev,
                    vibe: active ? '' : chip.prompt,
                    active_preset: null,
                  }))
                }
              >
                {t(chip.labelKey)}
              </button>
            );
          })}
        </div>
      </div>

      <div className="wc-sliders-stack">
        <div className="wc-group">
          <span className="wc-label">{t('waveEnergyLabel')}</span>
          <WaveSlider
            leftLabel={t('waveEnergyLow')}
            rightLabel={t('waveEnergyHigh')}
            valueLabel={pickTri(energyPct, t('waveEnergyLow'), t('waveEnergyHigh'))}
            valuePct={energyPct}
            ariaLabel={t('waveEnergyLabel')}
            formatTip={(v) => pickTri(v, t('waveEnergyLow'), t('waveEnergyHigh'))}
            onChangePct={(v) =>
              onChange((prev) => ({ ...prev, energy: v / 100, active_preset: null }))
            }
            onReset={() => onChange((prev) => ({ ...prev, energy: 0.5, active_preset: null }))}
          />
        </div>

        <div className="wc-group">
          <span className="wc-label">{t('waveMoodLabel')}</span>
          <WaveSlider
            leftLabel={t('waveMoodDark')}
            rightLabel={t('waveMoodBright')}
            valueLabel={pickTri(moodPct, t('waveMoodDark'), t('waveMoodBright'))}
            valuePct={moodPct}
            ariaLabel={t('waveMoodLabel')}
            formatTip={(v) => pickTri(v, t('waveMoodDark'), t('waveMoodBright'))}
            onChangePct={(v) =>
              onChange((prev) => ({ ...prev, mood: v / 100, active_preset: null }))
            }
            onReset={() => onChange((prev) => ({ ...prev, mood: 0.5, active_preset: null }))}
          />
        </div>
      </div>

      <div className="wc-group">
        <span className="wc-label">{t('waveVocalsLabel')}</span>
        <Segmented
          options={vocalOptions}
          value={draft.vocals}
          onChange={(vocals) => onChange((prev) => ({ ...prev, vocals, active_preset: null }))}
          ariaLabel={t('waveVocalsLabel')}
          className="wc-seg"
        />
      </div>
    </div>
  );
});
