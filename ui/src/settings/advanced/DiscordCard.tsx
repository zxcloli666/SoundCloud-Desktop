import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { DiscordRpcMode, DiscordRpcStatus } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { LinkChainIcon, MicIcon, Switch } from '../../ui';
import { SettingsCard, SettingsInfo, SettingsRow, SettingsSegmented } from '../primitives';

function effectiveStatus(mode: DiscordRpcMode, status: DiscordRpcStatus): DiscordRpcStatus {
  if (mode === 'activity') return 'app';
  if (mode === 'artist' && status === 'track') return 'artist';
  return status;
}

const DiscordConnectionRow = memo(function DiscordConnectionRow() {
  const t = useT();
  const status = useSlice('discord.status', (s) => s ?? 'idle');

  if (status === 'idle') {
    return (
      <div className="set-row" style={{ fontSize: 12.5 }}>
        <span className="set-muted">{t('stDiscordHint')}</span>
      </div>
    );
  }

  return (
    <div
      className="set-row"
      style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 12.5 }}
    >
      <span className="set-dot" data-tone={status === 'connected' ? 'ok' : 'warn'} />
      <span>{status === 'connected' ? t('stDiscordConnected') : t('stDiscordUnavailable')}</span>
      <SettingsInfo text={t('stDiscordHint')} />
    </div>
  );
});

const StatusPreview = memo(function StatusPreview({ shown }: { shown: DiscordRpcStatus }) {
  const t = useT();
  const title = useSlice('ui.player_track', (tr) => tr?.title || null);
  const artist = useSlice('ui.player_track', (tr) => tr?.artist || null);

  const label =
    shown === 'app'
      ? t('stDiscordStatusApp')
      : shown === 'track'
        ? (title ?? t('stDiscordSampleTrack'))
        : (artist ?? t('stDiscordSampleArtist'));

  return (
    <div className="set-preview-box">
      <span className="set-dot" style={{ width: 8, height: 8, background: '#23a55a' }} />
      <span className="set-truncate">
        <span className="set-muted">{t('stDiscordListening')} </span>
        <strong>{label}</strong>
      </span>
    </div>
  );
});

const LyricsPreview = memo(function LyricsPreview() {
  const t = useT();
  return (
    <div className="set-preview-box">
      <MicIcon size={14} />
      <span style={{ fontStyle: 'italic' }}>{t('stDiscordLyricsSample')}</span>
    </div>
  );
});

export const DiscordCard = memo(function DiscordCard() {
  const t = useT();
  const status = useSlice('discord.status', (s) => s ?? 'idle');
  const enabled = useSlice('settings.desktop', (s) => s?.discord_rpc_enabled ?? true);
  const mode = useSlice('settings.desktop', (s) => s?.discord_rpc_mode ?? 'track');
  const line = useSlice('settings.desktop', (s) => s?.discord_rpc_status ?? 'track');
  const lyrics = useSlice('settings.desktop', (s) => s?.discord_rpc_lyrics ?? false);
  const hidePaused = useSlice('settings.desktop', (s) => s?.discord_rpc_hide_paused ?? false);
  const showBtn = useSlice('settings.desktop', (s) => s?.discord_rpc_show_button ?? true);

  const shownStatus = effectiveStatus(mode, line);
  const lyricsAvailable = mode !== 'activity';

  const statusOptions =
    mode === 'artist'
      ? [
          { id: 'app' as const, label: t('stDiscordStatusApp') },
          { id: 'artist' as const, label: t('stDiscordStatusArtist') },
        ]
      : [
          { id: 'app' as const, label: t('stDiscordStatusApp') },
          { id: 'track' as const, label: t('stDiscordStatusTrack') },
          { id: 'artist' as const, label: t('stDiscordStatusArtist') },
        ];

  return (
    <SettingsCard
      title={t('stDiscordTitle')}
      desc={t('stDiscordDesc')}
      icon={<LinkChainIcon size={17} />}
      action={
        <div className="set-inline-row">
          {enabled && (
            <span
              className="set-dot"
              data-tone={
                status === 'connected' ? 'ok' : status === 'unavailable' ? 'warn' : undefined
              }
            />
          )}
          <Switch
            checked={enabled}
            label={t('stDiscordTitle')}
            onChange={(next) =>
              void rpc('settings.desktop_patch', { discord_rpc_enabled: next }).catch(() => {})
            }
          />
        </div>
      }
    >
      {enabled && (
        <>
          <DiscordConnectionRow />
          <SettingsRow title={t('stDiscordMode')}>
            <SettingsSegmented<DiscordRpcMode>
              value={mode}
              options={[
                { id: 'track', label: t('stDiscordModeTrack') },
                { id: 'artist', label: t('stDiscordModeArtist') },
                { id: 'activity', label: t('stDiscordModeActivity') },
              ]}
              onChange={(next) =>
                void rpc('settings.desktop_patch', { discord_rpc_mode: next }).catch(() => {})
              }
            />
          </SettingsRow>
          <SettingsRow
            title={t('stDiscordStatus')}
            desc={mode === 'activity' ? t('stDiscordStatusActivityHint') : undefined}
            info={mode === 'activity' ? undefined : t('stDiscordStatusDesc')}
            stacked
          >
            {mode !== 'activity' && (
              <SettingsSegmented<DiscordRpcStatus>
                value={shownStatus}
                full
                options={statusOptions}
                onChange={(next) =>
                  void rpc('settings.desktop_patch', { discord_rpc_status: next }).catch(() => {})
                }
              />
            )}
            <StatusPreview shown={shownStatus} />
          </SettingsRow>
          <SettingsRow
            title={t('stDiscordLyrics')}
            desc={!lyricsAvailable ? t('stDiscordLyricsActivityHint') : undefined}
            info={lyricsAvailable ? t('stDiscordLyricsDesc') : undefined}
            value={
              <Switch
                checked={lyrics && lyricsAvailable}
                disabled={!lyricsAvailable}
                label={t('stDiscordLyrics')}
                onChange={(next) =>
                  void rpc('settings.desktop_patch', { discord_rpc_lyrics: next }).catch(() => {})
                }
              />
            }
            stacked={lyrics && lyricsAvailable}
          >
            {lyrics && lyricsAvailable && <LyricsPreview />}
          </SettingsRow>
          <SettingsRow title={t('stDiscordHidePaused')} desc={t('stDiscordHidePausedDesc')}>
            <Switch
              checked={hidePaused}
              label={t('stDiscordHidePaused')}
              onChange={(next) =>
                void rpc('settings.desktop_patch', { discord_rpc_hide_paused: next }).catch(
                  () => {},
                )
              }
            />
          </SettingsRow>
          <SettingsRow title={t('stDiscordShowBtn')} desc={t('stDiscordShowBtnDesc')}>
            <Switch
              checked={showBtn}
              label={t('stDiscordShowBtn')}
              onChange={(next) =>
                void rpc('settings.desktop_patch', { discord_rpc_show_button: next }).catch(
                  () => {},
                )
              }
            />
          </SettingsRow>
        </>
      )}
    </SettingsCard>
  );
});
