import { memo, useCallback, useEffect } from 'react';
import { rpc, useSlice } from '../../core';
import type {
  LyricsHighlight,
  PlayerSink,
  SearchPlayback,
  SkipStuckAfterSec,
} from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { AudioLinesIcon, HeadphonesIcon, Switch, VolumeIcon } from '../../ui';
import { SettingsBlock, SettingsCard, SettingsRow, SettingsSegmented } from '../primitives';
import { SoundCard } from './AudioSoundCard';

const EMPTY_SINKS: PlayerSink[] = [];

const PlaybackCard = memo(function PlaybackCard() {
  const t = useT();
  const autoplay = useSlice('settings.core', (s) => s?.autoplay ?? true);
  const searchPb = useSlice('settings.core', (s) => s?.searchPlayback ?? 'results');
  const skipStuck = useSlice('settings.core', (s) => s?.skipStuckAfterSec ?? 0);
  const playAlt = useSlice('settings.core', (s) => s?.playAltUploads ?? true);
  const hoverPrev = useSlice('settings.core', (s) => s?.hoverPreviewDuringPlayback ?? false);
  const isPremium = useSlice('auth.session', (s) => s?.premium ?? false);

  return (
    <SettingsCard title={t('stPlaybackTitle')} icon={<HeadphonesIcon size={17} />}>
      <SettingsRow title={t('stAutoplay')} desc={t('stAutoplayDesc')}>
        <Switch
          checked={autoplay}
          label={t('stAutoplay')}
          onChange={(next) => void rpc('settings.patch', { autoplay: next }).catch(() => {})}
        />
      </SettingsRow>
      <SettingsRow title={t('stSearchPlayback')}>
        <SettingsSegmented<SearchPlayback>
          value={searchPb}
          options={[
            { id: 'similar', label: t('stSearchSimilar') },
            { id: 'results', label: t('stSearchResults') },
          ]}
          onChange={(next) => void rpc('settings.patch', { searchPlayback: next }).catch(() => {})}
        />
      </SettingsRow>
      <SettingsRow
        title={t('stSkipStuck')}
        desc={skipStuck > 0 ? t('stSkipStuckDesc', { count: skipStuck }) : undefined}
      >
        <SettingsSegmented
          value={String(skipStuck)}
          options={[
            { id: '0', label: t('stCrossfadeOff') },
            { id: '10', label: '10 s' },
            { id: '20', label: '20 s' },
            { id: '30', label: '30 s' },
            { id: '60', label: '60 s' },
          ]}
          onChange={(v) =>
            void rpc('settings.patch', {
              skipStuckAfterSec: Number(v) as SkipStuckAfterSec,
            }).catch(() => {})
          }
        />
      </SettingsRow>
      {!isPremium && (
        <SettingsRow title={t('stPlayAlt')} info={t('stPlayAltDesc')}>
          <Switch
            checked={playAlt}
            label={t('stPlayAlt')}
            onChange={(next) =>
              void rpc('settings.patch', { playAltUploads: next }).catch(() => {})
            }
          />
        </SettingsRow>
      )}
      <SettingsRow title={t('stHoverPreview')} desc={t('stHoverPreviewDesc')}>
        <Switch
          checked={hoverPrev}
          label={t('stHoverPreview')}
          onChange={(next) =>
            void rpc('settings.patch', { hoverPreviewDuringPlayback: next }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});

const LyricsCard = memo(function LyricsCard() {
  const t = useT();
  const highlight = useSlice('settings.core', (s) => s?.lyricsHighlight ?? 'word');
  const vis = useSlice('settings.core', (s) => s?.lyricsVisualizer ?? false);
  const comments = useSlice('settings.core', (s) => s?.floatingComments ?? true);

  return (
    <SettingsCard title={t('stLyricsTitle')} icon={<AudioLinesIcon size={17} />}>
      <SettingsRow title={t('stLyricsHighlight')}>
        <SettingsSegmented<LyricsHighlight>
          value={highlight}
          options={[
            { id: 'word', label: t('stLyricsWord') },
            { id: 'line', label: t('stLyricsLine') },
          ]}
          onChange={(next) => void rpc('settings.patch', { lyricsHighlight: next }).catch(() => {})}
        />
      </SettingsRow>
      <SettingsRow title={t('stLyricsVis')} desc={t('stLyricsVisDesc')}>
        <Switch
          checked={vis}
          label={t('stLyricsVis')}
          onChange={(next) =>
            void rpc('settings.patch', { lyricsVisualizer: next }).catch(() => {})
          }
        />
      </SettingsRow>
      <SettingsRow title={t('stFloatingComments')} desc={t('stFloatingCommentsDesc')}>
        <Switch
          checked={comments}
          label={t('stFloatingComments')}
          onChange={(next) =>
            void rpc('settings.patch', { floatingComments: next }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});

const DeviceOption = memo(function DeviceOption({
  label,
  active,
  disabled,
  onSelect,
}: {
  label: string;
  active: boolean;
  disabled: boolean;
  onSelect: () => void;
}) {
  return (
    <button
      type="button"
      role="radio"
      aria-checked={active}
      disabled={disabled}
      className="set-radio-row"
      onClick={onSelect}
    >
      <span className="set-radio-ring" aria-hidden="true">
        {active && <span className="set-radio-dot" />}
      </span>
      <span className="set-radio-label">{label}</span>
    </button>
  );
});

const AudioDeviceCard = memo(function AudioDeviceCard() {
  const t = useT();
  const devices = useSlice('player.output', (o) => o?.devices ?? EMPTY_SINKS);
  const selected = useSlice('player.output', (o) => o?.selected ?? null);
  const switching = useSlice('ui.settings_actions', (a) => a?.outputSwitching ?? false);

  const refresh = useCallback(() => {
    void rpc('output.list').catch(() => {});
  }, []);

  useEffect(() => {
    refresh();
    window.addEventListener('focus', refresh);
    return () => window.removeEventListener('focus', refresh);
  }, [refresh]);

  if (devices.length === 0) return null;

  const choose = (device: string | null) => {
    if (switching || selected === device) return;
    void rpc('ui.settings_set_output', { device }).catch(() => {});
  };

  return (
    <SettingsCard title={t('stAudioDevice')} icon={<VolumeIcon size={17} level={100} />}>
      <SettingsBlock>
        <div role="radiogroup" aria-label={t('stAudioDevice')} className="set-radio-list">
          <DeviceOption
            label={t('stAudioDeviceDefault')}
            active={selected === null}
            disabled={switching}
            onSelect={() => choose(null)}
          />
          {devices.map((dev) => (
            <DeviceOption
              key={dev.name}
              label={dev.description || dev.name}
              active={selected === dev.name}
              disabled={switching}
              onSelect={() => choose(dev.name)}
            />
          ))}
        </div>
      </SettingsBlock>
    </SettingsCard>
  );
});

export const AudioSection = memo(function AudioSection() {
  return (
    <>
      <SoundCard />
      <PlaybackCard />
      <LyricsCard />
      <AudioDeviceCard />
    </>
  );
});
