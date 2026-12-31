import { memo, useCallback, useEffect, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type {
  LyricsHighlight,
  LyricsVisualizerStyle,
  PlayerSink,
  SearchPlayback,
  SkipStuckAfterSec,
} from '../../core/gen/rpc';
import { useT } from '../../i18n';
import {
  ArrowDownToLineIcon,
  AudioLinesIcon,
  HeadphonesIcon,
  RefreshIcon,
  SpeakerIcon,
  Switch,
  VolumeIcon,
} from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';
import { SoundCard } from './AudioSoundCard';
import { LyricsLocalRows } from './LyricsLocalRows';
import './AudioDeviceCard.css';

const EMPTY_SINKS: PlayerSink[] = [];

const PlaybackCard = memo(function PlaybackCard() {
  const t = useT();
  const autoplay = useSlice('settings.core', (s) => s?.autoplay ?? true);
  const searchPb = useSlice('settings.core', (s) => s?.search_playback ?? 'results');
  const skipStuck = useSlice('settings.core', (s) => s?.skip_stuck_after_sec ?? 0);
  const playAlt = useSlice('settings.core', (s) => s?.play_alt_uploads ?? true);
  const hoverPrev = useSlice('settings.core', (s) => s?.hover_preview_during_playback ?? false);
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
          onChange={(next) => void rpc('settings.patch', { search_playback: next }).catch(() => {})}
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
            { id: '10', label: t('stSkipStuckSeconds', { count: 10 }) },
            { id: '20', label: t('stSkipStuckSeconds', { count: 20 }) },
            { id: '30', label: t('stSkipStuckSeconds', { count: 30 }) },
            { id: '60', label: t('stSkipStuckSeconds', { count: 60 }) },
          ]}
          onChange={(v) =>
            void rpc('settings.patch', {
              skip_stuck_after_sec: Number(v) as SkipStuckAfterSec,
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
              void rpc('settings.patch', { play_alt_uploads: next }).catch(() => {})
            }
          />
        </SettingsRow>
      )}
      <SettingsRow title={t('stHoverPreview')} desc={t('stHoverPreviewDesc')}>
        <Switch
          checked={hoverPrev}
          label={t('stHoverPreview')}
          onChange={(next) =>
            void rpc('settings.patch', { hover_preview_during_playback: next }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});

const DownloadCard = memo(function DownloadCard() {
  const t = useT();
  const autoLikes = useSlice('settings.desktop', (s) => s?.auto_download_likes ?? false);

  return (
    <SettingsCard title={t('stDownloadTitle')} icon={<ArrowDownToLineIcon size={17} />}>
      <SettingsRow title={t('stAutoDownloadLikes')} desc={t('stAutoDownloadLikesDesc')}>
        <Switch
          checked={autoLikes}
          label={t('stAutoDownloadLikes')}
          onChange={(next) =>
            void rpc('settings.desktop_patch', { auto_download_likes: next }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});

const LyricsCard = memo(function LyricsCard() {
  const t = useT();
  const highlight = useSlice('settings.core', (s) => s?.lyrics_highlight ?? 'word');
  const vis = useSlice('settings.core', (s) => s?.lyrics_visualizer ?? false);
  const visStyle = useSlice('settings.desktop', (s) => s?.lyrics_visualizer_style ?? 'bars');
  const comments = useSlice('settings.core', (s) => s?.floating_comments ?? true);

  return (
    <SettingsCard title={t('stLyricsTitle')} icon={<AudioLinesIcon size={17} />}>
      <SettingsRow title={t('stLyricsHighlight')}>
        <SettingsSegmented<LyricsHighlight>
          value={highlight}
          options={[
            { id: 'word', label: t('stLyricsWord') },
            { id: 'line', label: t('stLyricsLine') },
          ]}
          onChange={(next) =>
            void rpc('settings.patch', { lyrics_highlight: next }).catch(() => {})
          }
        />
      </SettingsRow>
      <SettingsRow title={t('stLyricsVis')} desc={t('stLyricsVisDesc')}>
        <Switch
          checked={vis}
          label={t('stLyricsVis')}
          onChange={(next) =>
            void rpc('settings.patch', { lyrics_visualizer: next }).catch(() => {})
          }
        />
      </SettingsRow>
      {vis && (
        <SettingsRow title={t('stLyricsVisStyle')} desc={t('stLyricsVisStyleDesc')}>
          <SettingsSegmented<LyricsVisualizerStyle>
            value={visStyle}
            options={[
              { id: 'bars', label: t('stLyricsVisBars') },
              { id: 'trap_nation', label: t('stLyricsVisTrapNation') },
            ]}
            onChange={(next) =>
              void rpc('settings.desktop_patch', { lyrics_visualizer_style: next }).catch(() => {})
            }
          />
        </SettingsRow>
      )}
      <SettingsRow title={t('stFloatingComments')} desc={t('stFloatingCommentsDesc')}>
        <Switch
          checked={comments}
          label={t('stFloatingComments')}
          onChange={(next) =>
            void rpc('settings.patch', { floating_comments: next }).catch(() => {})
          }
        />
      </SettingsRow>
      <LyricsLocalRows />
    </SettingsCard>
  );
});

const DeviceOption = memo(function DeviceOption({
  label,
  sub,
  tag,
  isDefaultRow,
  active,
  disabled,
  onSelect,
}: {
  label: string;
  sub?: string;
  tag?: string;
  isDefaultRow?: boolean;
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
      className="set-device-row"
      onClick={onSelect}
    >
      <span className="set-radio-ring" aria-hidden="true">
        {active && <span className="set-radio-dot" />}
      </span>
      <span className="set-device-icon" aria-hidden="true">
        {isDefaultRow ? <VolumeIcon size={14} level={100} /> : <SpeakerIcon size={14} />}
      </span>
      <span className="set-device-text">
        <span className="set-device-name">{label}</span>
        {sub && <span className="set-device-sub">{sub}</span>}
      </span>
      {tag && <SettingsChip tone={active ? 'accent' : undefined}>{tag}</SettingsChip>}
    </button>
  );
});

const AudioDeviceCard = memo(function AudioDeviceCard() {
  const t = useT();
  const devices = useSlice('player.output', (o) => o?.devices ?? EMPTY_SINKS);
  const selected = useSlice('player.output', (o) => o?.selected ?? null);
  const switching = useSlice('ui.settings_actions', (a) => a?.output_switching ?? false);
  const [refreshing, setRefreshing] = useState(false);

  const refresh = useCallback(() => {
    setRefreshing(true);
    void rpc('output.list')
      .catch(() => {})
      .finally(() => setRefreshing(false));
  }, []);

  useEffect(() => {
    refresh();
    window.addEventListener('focus', refresh);
    return () => window.removeEventListener('focus', refresh);
  }, [refresh]);

  const activeName = selected ?? devices.find((d) => d.is_active)?.name ?? null;
  const defaultSink = devices.find((d) => d.is_default);

  const choose = (device: string | null) => {
    if (switching || activeName === device) return;
    void rpc('ui.settings_set_output', { device }).catch(() => {});
  };

  return (
    <SettingsCard
      title={t('stAudioDevice')}
      desc={t('stAudioDeviceDesc')}
      icon={<VolumeIcon size={17} level={100} />}
      action={
        <SettingsButton
          tone="quiet"
          icon={<RefreshIcon size={13} />}
          label={t('stAudioDeviceRefresh')}
          disabled={refreshing || switching}
          onClick={refresh}
        />
      }
    >
      <SettingsBlock>
        <div role="radiogroup" aria-label={t('stAudioDevice')} className="set-device-list">
          <DeviceOption
            label={t('stAudioDeviceDefault')}
            sub={defaultSink ? defaultSink.description || defaultSink.name : undefined}
            isDefaultRow
            active={activeName === null}
            disabled={switching}
            onSelect={() => choose(null)}
          />
          {devices.map((dev) => (
            <DeviceOption
              key={dev.name}
              label={dev.description || dev.name}
              tag={dev.is_default ? t('stAudioDeviceSystemTag') : undefined}
              active={activeName === dev.name}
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
      <DownloadCard />
      <LyricsCard />
      <AudioDeviceCard />
    </>
  );
});
