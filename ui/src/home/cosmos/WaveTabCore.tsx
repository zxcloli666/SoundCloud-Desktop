import { memo } from 'react';
import { useT } from '../../i18n';
import { SeedPicker } from './SeedPicker';
import type { WavePreset, WaveTuningDraft } from './types';
import { WavePresetBar } from './WavePresetBar';
import { WaveSlider } from './WaveSlider';

type WaveTabCoreProps = {
  draft: WaveTuningDraft;
  customPresets: ReadonlyArray<WavePreset>;
  onChange: (updater: (prev: WaveTuningDraft) => WaveTuningDraft) => void;
  onSavePreset: (name: string) => void;
  onDeletePreset: (id: string) => void;
};

export const WaveTabCore = memo(function WaveTabCore({
  draft,
  customPresets,
  onChange,
  onSavePreset,
  onDeletePreset,
}: WaveTabCoreProps) {
  const t = useT();

  const discoveryPct = Math.round(draft.discovery * 100);
  const popPct = Math.round(draft.popularity * 100);
  const focusPct = Math.round(draft.focus * 100);
  const sourcePct = Math.round(draft.source_balance * 100);

  const pickTri = (pct: number, low: string, mid: string, high: string) =>
    pct <= 35 ? low : pct >= 65 ? high : mid;

  const balance = t('wavePopBalance');

  return (
    <div className="wc-tab-pane">
      <WavePresetBar
        draft={draft}
        customPresets={customPresets}
        onChange={onChange}
        onSavePreset={onSavePreset}
        onDeletePreset={onDeletePreset}
      />

      <SeedPicker
        anchor={draft.anchor}
        seedTracks={draft.seed_tracks}
        seedArtists={draft.seed_artists}
        onAnchorChange={(anchor) => onChange((prev) => ({ ...prev, anchor, active_preset: null }))}
        onSeedsChange={(seed_tracks, seed_artists) =>
          onChange((prev) => ({ ...prev, seed_tracks, seed_artists, active_preset: null }))
        }
      />

      <div className="wc-sliders-stack">
        <WaveSlider
          leftLabel={t('waveDiscoveryMine')}
          rightLabel={t('waveDiscoveryOpen')}
          valueLabel={`${discoveryPct}%`}
          valuePct={discoveryPct}
          formatTip={(v) => `${Math.round(v)}%`}
          onChangePct={(v) =>
            onChange((prev) => ({ ...prev, discovery: v / 100, active_preset: null }))
          }
          onReset={() => onChange((prev) => ({ ...prev, discovery: 0.5, active_preset: null }))}
        />

        <WaveSlider
          leftLabel={t('wavePopUnder')}
          rightLabel={t('wavePopHits')}
          valueLabel={pickTri(popPct, t('wavePopUnder'), balance, t('wavePopHits'))}
          valuePct={popPct}
          formatTip={(v) => pickTri(v, t('wavePopUnder'), balance, t('wavePopHits'))}
          onChangePct={(v) =>
            onChange((prev) => ({ ...prev, popularity: v / 100, active_preset: null }))
          }
          onReset={() => onChange((prev) => ({ ...prev, popularity: 0.5, active_preset: null }))}
        />

        <WaveSlider
          leftLabel={t('waveFocusTight')}
          rightLabel={t('waveFocusWide')}
          valueLabel={pickTri(focusPct, t('waveFocusTight'), balance, t('waveFocusWide'))}
          valuePct={focusPct}
          formatTip={(v) => pickTri(v, t('waveFocusTight'), balance, t('waveFocusWide'))}
          onChangePct={(v) =>
            onChange((prev) => ({ ...prev, focus: v / 100, active_preset: null }))
          }
          onReset={() => onChange((prev) => ({ ...prev, focus: 0.5, active_preset: null }))}
        />

        <WaveSlider
          leftLabel={t('waveSourceSoundFull')}
          rightLabel={t('waveSourceSceneFull')}
          valueLabel={pickTri(sourcePct, t('waveSourceSound'), balance, t('waveSourceScene'))}
          valuePct={sourcePct}
          formatTip={(v) => pickTri(v, t('waveSourceSound'), balance, t('waveSourceScene'))}
          onChangePct={(v) =>
            onChange((prev) => ({ ...prev, source_balance: v / 100, active_preset: null }))
          }
          onReset={() =>
            onChange((prev) => ({ ...prev, source_balance: 0.5, active_preset: null }))
          }
        />
      </div>
    </div>
  );
});
