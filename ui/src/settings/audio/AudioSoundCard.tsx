import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { CrossfadeCurve, StreamQuality } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { AudioLinesIcon, SlidersIcon, Switch } from '../../ui';
import {
  PremiumBadge,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRange,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';

const StreamQualityRow = memo(function StreamQualityRow() {
  const t = useT();
  const stored = useSlice('settings.core', (s) => s?.stream_quality ?? 'auto');
  const isPremium = useSlice('auth.session', (s) => s?.premium ?? false);
  const playingQuality = useSlice('player.now', (s) => s?.quality ?? null);
  const playingSource = useSlice('player.now', (s) => s?.source ?? null);

  const effective: StreamQuality = stored === 'uq' && !isPremium ? 'hq' : stored;

  const tierDesc =
    effective === 'sq'
      ? t('stQualitySqDesc')
      : effective === 'hq'
        ? t('stQualityHqDesc')
        : effective === 'uq'
          ? t('stQualityUqDesc')
          : t('stQualityAutoDesc');

  const options: ReadonlyArray<{
    id: StreamQuality;
    label: string;
    disabled?: boolean;
    adornment?: ReturnType<typeof PremiumBadge>;
  }> = [
    { id: 'auto', label: t('stQualityAuto') },
    { id: 'sq', label: t('stQualitySq') },
    { id: 'hq', label: t('stQualityHq') },
    {
      id: 'uq',
      label: t('stQualityUq'),
      disabled: !isPremium,
      adornment: !isPremium ? <PremiumBadge /> : undefined,
    },
  ];

  return (
    <SettingsRow
      title={
        <>
          <span>{t('stStreamQuality')}</span>
          {playingQuality && (
            <span
              className="set-inline-row"
              style={{ gap: 5, marginLeft: 4 }}
              title={t('stQualityNow')}
            >
              <SettingsChip>{playingQuality.toUpperCase()}</SettingsChip>
              {playingSource === 'storage' && (
                <SettingsChip tone="ok">{t('stQualityCdn')}</SettingsChip>
              )}
            </span>
          )}
        </>
      }
      info={
        <div>
          <div>{tierDesc}</div>
          {!isPremium && <div style={{ marginTop: 6 }}>{t('stQualityLocked')}</div>}
        </div>
      }
    >
      <SettingsSegmented
        value={effective}
        options={options}
        onChange={(next) => void rpc('settings.patch', { stream_quality: next }).catch(() => {})}
      />
    </SettingsRow>
  );
});

const CrossfadeRows = memo(function CrossfadeRows() {
  const t = useT();
  const sec = useSlice('settings.core', (s) => s?.crossfade_sec ?? 0);
  const curve = useSlice('settings.core', (s) => s?.crossfade_curve ?? 'equal_power');

  const fadePath =
    curve === 'linear'
      ? 'M 0 10 L 140 10 L 260 54'
      : curve === 'smooth'
        ? 'M 0 10 L 130 10 C 180 10, 210 54, 260 54'
        : 'M 0 10 L 130 10 Q 220 12, 260 54';

  const risePath =
    curve === 'linear'
      ? 'M 140 54 L 260 10 L 400 10'
      : curve === 'smooth'
        ? 'M 140 54 C 190 54, 220 10, 270 10 L 400 10'
        : 'M 140 54 Q 180 12, 270 10 L 400 10';

  return (
    <>
      <SettingsRow
        title={t('stCrossfade')}
        desc={sec > 0 ? t('stCrossfadeDesc', { count: sec }) : undefined}
        value={
          <SettingsChip tone={sec > 0 ? 'accent' : undefined}>
            {sec > 0 ? t('stSkipStuckSeconds', { count: sec }) : t('stCrossfadeOff')}
          </SettingsChip>
        }
        stacked
      >
        <div
          style={{
            height: 60,
            borderRadius: 12,
            border: '1px solid var(--set-line)',
            background: 'var(--set-well)',
            overflow: 'hidden',
            marginBottom: 8,
          }}
        >
          <svg
            viewBox="0 0 400 64"
            preserveAspectRatio="none"
            style={{ width: '100%', height: '100%' }}
          >
            <path
              d={sec > 0 ? fadePath : 'M 0 10 L 200 10 L 200 54'}
              fill="none"
              stroke="rgb(var(--ink) / 0.45)"
              strokeWidth={2}
            />
            <path
              d={sec > 0 ? risePath : 'M 200 54 L 200 10 L 400 10'}
              fill="none"
              stroke="var(--color-accent)"
              strokeWidth={2.2}
            />
          </svg>
        </div>
        <SettingsRange
          value={sec}
          min={0}
          max={12}
          step={1}
          ariaLabel={t('stCrossfade')}
          onChange={(v) => void rpc('settings.patch', { crossfade_sec: v }).catch(() => {})}
        />
      </SettingsRow>

      {sec > 0 && (
        <SettingsRow title={t('stCrossfadeCurve')}>
          <SettingsSegmented<CrossfadeCurve>
            value={curve}
            options={[
              { id: 'equal_power', label: t('stCurveEqual') },
              { id: 'linear', label: t('stCurveLinear') },
              { id: 'smooth', label: t('stCurveSmooth') },
            ]}
            onChange={(next) =>
              void rpc('settings.patch', { crossfade_curve: next }).catch(() => {})
            }
          />
        </SettingsRow>
      )}
    </>
  );
});

export const SoundCard = memo(function SoundCard() {
  const t = useT();
  const norm = useSlice('settings.core', (s) => s?.normalize_volume ?? true);
  const skipSilence = useSlice('settings.core', (s) => s?.skip_silence ?? false);
  const noRemixes = useSlice('settings.core', (s) => s?.soundwave_no_remixes ?? false);
  const volumeBoost200 = useSlice('settings.desktop', (s) => s?.volume_boost_200 ?? false);
  const curVolume = useSlice('player.now', (n) => n?.volume ?? 100);

  return (
    <SettingsCard
      title={t('stSoundTitle')}
      icon={<AudioLinesIcon size={17} />}
      action={
        <SettingsButton
          icon={<SlidersIcon size={13} />}
          label={t('stOpenSoundConsole')}
          onClick={() => void rpc('ui.open_sound_section', { section: 'eq' }).catch(() => {})}
        />
      }
    >
      <StreamQualityRow />
      <SettingsRow title={t('stNormalize')} desc={t('stNormalizeDesc')}>
        <Switch
          checked={norm}
          label={t('stNormalize')}
          onChange={(next) =>
            void rpc('settings.patch', { normalize_volume: next }).catch(() => {})
          }
        />
      </SettingsRow>
      <SettingsRow title={t('stSkipSilence')} info={t('stSkipSilenceDesc')}>
        <Switch
          checked={skipSilence}
          label={t('stSkipSilence')}
          onChange={(next) => void rpc('settings.patch', { skip_silence: next }).catch(() => {})}
        />
      </SettingsRow>
      <SettingsRow title={t('stVolumeBoost200')} desc={t('stVolumeBoost200Desc')}>
        <Switch
          checked={volumeBoost200}
          label={t('stVolumeBoost200')}
          onChange={(next) => {
            void rpc('settings.desktop_patch', { volume_boost_200: next }).catch(() => {});
            if (!next && curVolume > 150) {
              void rpc('player.set_volume', { volume: 150 }).catch(() => {});
            }
          }}
        />
      </SettingsRow>
      <SettingsRow title={t('homeNoRemixes')}>
        <Switch
          checked={noRemixes}
          label={t('homeNoRemixes')}
          onChange={(next) =>
            void rpc('settings.patch', { soundwave_no_remixes: next }).catch(() => {})
          }
        />
      </SettingsRow>
      <CrossfadeRows />
    </SettingsCard>
  );
});
