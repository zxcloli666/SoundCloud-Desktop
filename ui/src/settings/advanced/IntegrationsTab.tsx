import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { DiscordRpcMode, DiscordRpcStatus, ImportSyncEntry } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { LinkChainIcon, Switch } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';
import { ObsCard } from './ObsCard';

const EMPTY_SYNC: ImportSyncEntry[] = [];

const DiscordCard = memo(function DiscordCard() {
  const t = useT();
  const status = useSlice('discord.status', (s) => s ?? 'idle');
  const enabled = useSlice('settings.desktop', (s) => s?.discordRpcEnabled ?? true);
  const mode = useSlice('settings.desktop', (s) => s?.discordRpcMode ?? 'track');
  const line = useSlice('settings.desktop', (s) => s?.discordRpcStatus ?? 'track');
  const lyrics = useSlice('settings.desktop', (s) => s?.discordRpcLyrics ?? false);
  const hidePaused = useSlice('settings.desktop', (s) => s?.discordRpcHidePaused ?? false);
  const showBtn = useSlice('settings.desktop', (s) => s?.discordRpcShowButton ?? true);

  return (
    <SettingsCard
      title={t('stDiscordTitle')}
      desc={t('stDiscordDesc')}
      icon={<LinkChainIcon size={17} />}
      action={
        <div className="set-inline-row">
          <span className="set-dot" data-tone={status === 'connected' ? 'ok' : undefined} />
          <Switch
            checked={enabled}
            label={t('stDiscordTitle')}
            onChange={(next) =>
              void rpc('settings.desktop_patch', { discordRpcEnabled: next }).catch(() => {})
            }
          />
        </div>
      }
    >
      {enabled && (
        <>
          <SettingsRow title={t('stDiscordMode')}>
            <SettingsSegmented<DiscordRpcMode>
              value={mode}
              options={[
                { id: 'track', label: 'Track' },
                { id: 'artist', label: 'Artist' },
                { id: 'activity', label: 'Activity' },
              ]}
              onChange={(next) =>
                void rpc('settings.desktop_patch', { discordRpcMode: next }).catch(() => {})
              }
            />
          </SettingsRow>
          <SettingsRow title={t('stDiscordStatus')}>
            <SettingsSegmented<DiscordRpcStatus>
              value={line}
              options={[
                { id: 'app', label: 'App' },
                { id: 'track', label: 'Track' },
                { id: 'artist', label: 'Artist' },
              ]}
              onChange={(next) =>
                void rpc('settings.desktop_patch', { discordRpcStatus: next }).catch(() => {})
              }
            />
          </SettingsRow>
          <SettingsRow title={t('stDiscordLyrics')}>
            <Switch
              checked={lyrics}
              label={t('stDiscordLyrics')}
              onChange={(next) =>
                void rpc('settings.desktop_patch', { discordRpcLyrics: next }).catch(() => {})
              }
            />
          </SettingsRow>
          <SettingsRow title={t('stDiscordHidePaused')}>
            <Switch
              checked={hidePaused}
              label={t('stDiscordHidePaused')}
              onChange={(next) =>
                void rpc('settings.desktop_patch', { discordRpcHidePaused: next }).catch(() => {})
              }
            />
          </SettingsRow>
          <SettingsRow title={t('stDiscordShowBtn')}>
            <Switch
              checked={showBtn}
              label={t('stDiscordShowBtn')}
              onChange={(next) =>
                void rpc('settings.desktop_patch', { discordRpcShowButton: next }).catch(() => {})
              }
            />
          </SettingsRow>
        </>
      )}
    </SettingsCard>
  );
});

const ScrobbleCard = memo(function ScrobbleCard() {
  const t = useT();
  const enabled = useSlice('settings.core', (s) => s?.scrobbleEnabled ?? true);
  const nowPlaying = useSlice('settings.core', (s) => s?.scrobbleNowPlaying ?? true);
  const lastfm = useSlice('scrobble.state', (s) => s?.lastfm ?? null);
  const lb = useSlice('scrobble.state', (s) => s?.listenbrainz ?? null);
  const livePhase = useSlice('scrobble.live', (s) => s?.phase ?? 'idle');
  const [lbToken, setLbToken] = useState('');

  return (
    <SettingsCard
      title={t('stScrobbleTitle')}
      desc={t('stScrobbleDesc')}
      icon={<LinkChainIcon size={17} />}
      action={
        <div className="set-inline-row">
          {livePhase !== 'idle' && <SettingsChip tone="ok">{livePhase}</SettingsChip>}
          <Switch
            checked={enabled}
            label={t('stScrobbleTitle')}
            onChange={(next) =>
              void rpc('settings.patch', { scrobbleEnabled: next }).catch(() => {})
            }
          />
        </div>
      }
    >
      <SettingsRow title="Last.fm" desc={lastfm?.profile?.name ?? undefined}>
        {lastfm?.profile ? (
          <SettingsButton
            tone="danger"
            label={t('stScrobbleDisconnect')}
            onClick={() => void rpc('scrobble.disconnect', { service: 'lastfm' }).catch(() => {})}
          />
        ) : (
          <div className="set-inline-row">
            <SettingsButton
              tone="accent"
              label={t('stScrobbleConnect')}
              onClick={() => void rpc('scrobble.lastfm_auth_start').catch(() => {})}
            />
            <SettingsButton
              tone="quiet"
              label="Finish"
              onClick={() => void rpc('scrobble.lastfm_auth_finish').catch(() => {})}
            />
          </div>
        )}
      </SettingsRow>
      <SettingsRow
        title="ListenBrainz"
        desc={lb?.profile?.name ?? undefined}
        stacked={!lb?.profile}
      >
        {lb?.profile ? (
          <SettingsButton
            tone="danger"
            label={t('stScrobbleDisconnect')}
            onClick={() =>
              void rpc('scrobble.disconnect', { service: 'listenbrainz' }).catch(() => {})
            }
          />
        ) : (
          <div className="set-inline-row">
            <input
              type="password"
              value={lbToken}
              placeholder="ListenBrainz user token"
              className="set-input"
              style={{ flex: 1 }}
              onChange={(e) => setLbToken(e.target.value)}
            />
            <SettingsButton
              tone="accent"
              label={t('stScrobbleConnect')}
              onClick={() => {
                if (!lbToken.trim()) return;
                void rpc('scrobble.listenbrainz_connect', { token: lbToken.trim() })
                  .then(() => setLbToken(''))
                  .catch(() => {});
              }}
            />
          </div>
        )}
      </SettingsRow>
      <SettingsRow title={t('stScrobbleNowPlaying')}>
        <Switch
          checked={nowPlaying}
          label={t('stScrobbleNowPlaying')}
          onChange={(next) =>
            void rpc('settings.patch', { scrobbleNowPlaying: next }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});

const ImportCards = memo(function ImportCards() {
  const t = useT();
  const entries = useSlice('import.sync', (s) => s?.entries ?? EMPTY_SYNC);
  const ymConnected = useSlice('import.sync', (s) => s?.ymConnected ?? false);

  return (
    <SettingsCard
      title={t('stImportTitle')}
      icon={<LinkChainIcon size={17} />}
      action={
        <SettingsButton
          tone="accent"
          label={t('stImportOpen')}
          onClick={() => void rpc('import.open_dialog', null).catch(() => {})}
        />
      }
    >
      {entries.map((item) => (
        <SettingsRow key={item.id} title={item.title} desc={item.kind}>
          <Switch
            checked={item.enabled}
            label={item.title}
            onChange={(next) =>
              void rpc(next ? 'import.sync_resume' : 'import.sync_disable', { id: item.id }).catch(
                () => {},
              )
            }
          />
        </SettingsRow>
      ))}
      {ymConnected && (
        <SettingsBlock>
          <SettingsButton
            tone="danger"
            label="Disconnect Yandex Music"
            onClick={() => void rpc('import.sync_disconnect_ym').catch(() => {})}
          />
        </SettingsBlock>
      )}
    </SettingsCard>
  );
});

export const IntegrationsTab = memo(function IntegrationsTab() {
  return (
    <>
      <DiscordCard />
      <ScrobbleCard />
      <ObsCard />
      <ImportCards />
    </>
  );
});
