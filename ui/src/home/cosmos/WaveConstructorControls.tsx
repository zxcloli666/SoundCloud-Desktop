import { memo, useState } from 'react';
import { useT } from '../../i18n';
import {
  isTabTuned,
  type VibeStatus,
  type WaveConstructorTab,
  type WavePreset,
  type WaveTuningDraft,
} from './types';
import { WaveTabCore } from './WaveTabCore';
import { WaveTabFilters } from './WaveTabFilters';
import { WaveTabSound } from './WaveTabSound';

type ControlsProps = {
  draft: WaveTuningDraft;
  customPresets: ReadonlyArray<WavePreset>;
  vibeStatus: VibeStatus;
  onChange: (updater: (prev: WaveTuningDraft) => WaveTuningDraft) => void;
  onSavePreset: (name: string) => void;
  onDeletePreset: (id: string) => void;
};

const TABS: ReadonlyArray<{
  id: WaveConstructorTab;
  labelKey: 'waveTabCore' | 'waveTabSound' | 'waveTabFilters';
}> = [
  { id: 'core', labelKey: 'waveTabCore' },
  { id: 'sound', labelKey: 'waveTabSound' },
  { id: 'filters', labelKey: 'waveTabFilters' },
];

export const WaveConstructorControls = memo(function WaveConstructorControls({
  draft,
  customPresets,
  vibeStatus,
  onChange,
  onSavePreset,
  onDeletePreset,
}: ControlsProps) {
  const t = useT();
  const [tab, setTab] = useState<WaveConstructorTab>('core');

  return (
    <div className="wc-controls">
      <div className="wc-tabs" role="tablist" aria-label={t('waveCosmosTitle')}>
        {TABS.map((item) => {
          const selected = tab === item.id;
          const tuned = isTabTuned(draft, item.id);
          return (
            <button
              key={item.id}
              type="button"
              role="tab"
              aria-selected={selected}
              data-ui={`wave-tab-${item.id}`}
              className={selected ? 'wc-tab is-active' : 'wc-tab'}
              onClick={() => setTab(item.id)}
            >
              <span>{t(item.labelKey)}</span>
              {tuned && <span className="wc-tab__dot" aria-hidden="true" />}
            </button>
          );
        })}
      </div>

      {tab === 'core' && (
        <WaveTabCore
          draft={draft}
          customPresets={customPresets}
          onChange={onChange}
          onSavePreset={onSavePreset}
          onDeletePreset={onDeletePreset}
        />
      )}

      {tab === 'sound' && (
        <WaveTabSound draft={draft} vibeStatus={vibeStatus} onChange={onChange} />
      )}

      {tab === 'filters' && <WaveTabFilters draft={draft} onChange={onChange} />}
    </div>
  );
});
