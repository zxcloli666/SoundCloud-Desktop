import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { AlertCircleIcon, AudioLinesIcon, formatTime, Meter, RefreshIcon, Switch } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
} from '../primitives';
import { LastfmTile, ListenbrainzTile } from './ScrobbleTiles';

const ScrobbleLivePanel = memo(function ScrobbleLivePanel({ paused }: { paused: boolean }) {
  const t = useT();
  const live = useSlice('scrobble.live', (s) => s);
  const pending = useSlice(
    'scrobble.state',
    (s) => (s?.lastfm.pending ?? 0) + (s?.listenbrainz.pending ?? 0),
  );
  const lastError = useSlice('scrobble.state', (s) => s?.last_error ?? null);
  const refreshing = useSlice('ui.settings_actions', (a) => a?.scrobble_refreshing ?? false);

  const phase = live?.phase ?? 'idle';
  const played = live?.played ?? 0;
  const threshold = live?.threshold ?? 0;
  const sent = live?.sent ?? 0;
  const ratio = phase === 'scrobbled' ? 1 : threshold > 0 ? Math.min(1, played / threshold) : 0;

  const statusText = paused
    ? t('stScrobblePaused')
    : phase === 'scrobbled'
      ? t('stScrobbleLiveScrobbled')
      : phase === 'short'
        ? t('stScrobbleLiveShort')
        : phase === 'listening'
          ? t('stScrobbleLiveListening', { time: formatTime(Math.max(0, threshold - played)) })
          : t('stScrobbleLiveIdle');

  const retry = () => {
    if (refreshing) return;
    void rpc('ui.settings_scrobble_refresh').catch(() => {});
  };

  return (
    <SettingsBlock>
      <div className="set-scrobble-live" style={{ flexDirection: 'column', alignItems: 'stretch' }}>
        <div className="set-inline-row" style={{ justifyContent: 'space-between' }}>
          <span style={{ fontSize: 12.5, fontWeight: 600 }}>{t('stScrobbleLiveTitle')}</span>
          <div className="set-inline-row" style={{ gap: 6 }}>
            {pending > 0 && (
              <SettingsChip tone="warn">{t('stScrobblePending', { count: pending })}</SettingsChip>
            )}
            {sent > 0 && (
              <SettingsChip tone="ok">{t('stScrobbleLiveSession', { count: sent })}</SettingsChip>
            )}
          </div>
        </div>
        <div className="set-inline-row" style={{ justifyContent: 'space-between' }}>
          <span
            className={phase === 'scrobbled' && !paused ? '' : 'set-muted'}
            style={{ fontSize: 12.5 }}
          >
            {statusText}
          </span>
          {(pending > 0 || lastError) && (
            <SettingsButton
              tone="quiet"
              icon={<RefreshIcon size={12} />}
              label={t('stScrobbleRetry')}
              disabled={refreshing}
              onClick={retry}
            />
          )}
        </div>
        {!paused && (phase === 'listening' || phase === 'scrobbled') && (
          <Meter value={ratio} tone={phase === 'scrobbled' ? 'ok' : 'accent'} />
        )}
        {lastError && (
          <div className="set-notice" data-tone="bad" style={{ margin: 0 }}>
            <span className="set-notice__icon">
              <AlertCircleIcon size={14} />
            </span>
            <span>
              {lastError.service}: {lastError.detail}
            </span>
          </div>
        )}
      </div>
    </SettingsBlock>
  );
});

export const ScrobbleCard = memo(function ScrobbleCard() {
  const t = useT();
  const enabled = useSlice('settings.core', (s) => s?.scrobble_enabled ?? true);
  const nowPlaying = useSlice('settings.core', (s) => s?.scrobble_now_playing ?? true);
  const linked = useSlice('scrobble.state', (s) =>
    Boolean(s?.lastfm.profile || s?.listenbrainz.profile),
  );

  return (
    <SettingsCard
      title={t('stScrobbleTitle')}
      desc={t('stScrobbleDesc')}
      info={t('stScrobbleRules')}
      icon={<AudioLinesIcon size={17} />}
      action={
        <Switch
          checked={enabled}
          label={t('stScrobbleTitle')}
          onChange={(next) =>
            void rpc('settings.patch', { scrobble_enabled: next }).catch(() => {})
          }
        />
      }
    >
      <SettingsBlock>
        <div className="set-grid-2">
          <LastfmTile />
          <ListenbrainzTile />
        </div>
      </SettingsBlock>
      {linked && <ScrobbleLivePanel paused={!enabled} />}
      <div className={enabled ? undefined : 'set-row-dim'}>
        <SettingsRow title={t('stScrobbleNowPlaying')} desc={t('stScrobbleNowPlayingDesc')}>
          <Switch
            checked={nowPlaying}
            disabled={!enabled}
            label={t('stScrobbleNowPlaying')}
            onChange={(next) =>
              void rpc('settings.patch', { scrobble_now_playing: next }).catch(() => {})
            }
          />
        </SettingsRow>
      </div>
    </SettingsCard>
  );
});
