import { memo, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { LastfmAuthFailure, ScrobbleTokenError } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { OpenExternalIcon } from '../../ui';
import { SettingsButton, SettingsChip } from '../primitives';

const LB_TOKEN_URL = 'https://listenbrainz.org/settings/';

const AUTH_ERROR_KEYS: Record<LastfmAuthFailure, MessageKey> = {
  network: 'stScrobbleAuthNetwork',
  refused: 'stScrobbleAuthRefused',
  failed: 'stScrobbleAuthError',
  timeout: 'stScrobbleAuthTimeout',
};

const LB_ERROR_KEYS: Record<ScrobbleTokenError, MessageKey> = {
  invalid: 'stScrobbleTokenInvalid',
  network: 'stScrobbleNetworkError',
};

export const LastfmTile = memo(function LastfmTile() {
  const t = useT();
  const lastfm = useSlice('scrobble.state', (s) => s?.lastfm ?? null);
  const auth = useSlice('scrobble.state', (s) => s?.lastfm_auth ?? { phase: 'idle' as const });
  const busy = useSlice('ui.settings_actions', (a) => a?.scrobble_lfm_busy ?? false);
  const authPhaseRef = useRef(auth.phase);
  authPhaseRef.current = auth.phase;

  useEffect(() => {
    const onFocus = () => {
      if (authPhaseRef.current === 'waiting') {
        void rpc('ui.settings_scrobble_action', { action: 'lastfm_finish' }).catch(() => {});
      }
    };
    window.addEventListener('focus', onFocus);
    return () => window.removeEventListener('focus', onFocus);
  }, []);

  const profile = lastfm?.profile ?? null;

  const startAuth = () => {
    if (busy) return;
    void rpc('ui.settings_scrobble_action', { action: 'lastfm_start' }).catch(() => {});
  };

  const finishAuth = () => {
    if (busy) return;
    void rpc('ui.settings_scrobble_action', { action: 'lastfm_finish' }).catch(() => {});
  };

  const cancelAuth = () => {
    void rpc('ui.settings_scrobble_action', { action: 'lastfm_cancel' }).catch(() => {});
  };

  const disconnect = () => {
    if (busy) return;
    void rpc('ui.settings_scrobble_action', { action: 'disconnect_lastfm' }).catch(() => {});
  };

  return (
    <div className="set-scrobble-tile">
      <div className="set-inline-row" style={{ justifyContent: 'space-between' }}>
        <strong style={{ fontSize: 13.5 }}>Last.fm</strong>
        {profile && <SettingsChip tone="ok">{t('stScrobbleConnected')}</SettingsChip>}
      </div>

      {profile ? (
        <>
          <div style={{ fontSize: 13, fontWeight: 500 }}>{profile.name}</div>
          {profile.playcount !== null && (
            <span className="set-muted">{t('stScrobblePlays', { count: profile.playcount })}</span>
          )}
          <div className="set-inline-row">
            {profile.url && (
              <SettingsButton
                tone="quiet"
                icon={<OpenExternalIcon size={12} />}
                label={t('stScrobbleOpenProfile')}
                onClick={() => void rpc('opener.open_url', { url: profile.url! }).catch(() => {})}
              />
            )}
            <SettingsButton
              tone="danger"
              label={t('stScrobbleDisconnect')}
              disabled={busy}
              onClick={disconnect}
            />
          </div>
        </>
      ) : lastfm?.available === false ? (
        <span className="set-muted">{t('stScrobbleUnavailable')}</span>
      ) : auth.phase === 'connecting' ? (
        <>
          <span className="set-muted">{t('stScrobbleConnecting')}</span>
          <SettingsButton tone="quiet" label={t('cancel')} onClick={cancelAuth} />
        </>
      ) : auth.phase === 'waiting' ? (
        <>
          <span className="set-muted">{t('stScrobbleWaiting')}</span>
          <div className="set-inline-row">
            <SettingsButton
              tone="accent"
              label={t('stScrobbleCheckNow')}
              disabled={busy}
              onClick={finishAuth}
            />
            <SettingsButton tone="quiet" label={t('cancel')} onClick={cancelAuth} />
          </div>
        </>
      ) : auth.phase === 'manual' ? (
        <>
          <span className="set-muted">{t('stScrobbleOpenFailed')}</span>
          <div className="set-cmd-row">
            <code>{auth.url}</code>
            <SettingsButton
              tone="quiet"
              label={t('sndEqCopy')}
              onClick={() => void navigator.clipboard?.writeText(auth.url)}
            />
          </div>
          <div className="set-inline-row">
            <SettingsButton
              tone="accent"
              label={t('stScrobbleCheckNow')}
              disabled={busy}
              onClick={finishAuth}
            />
            <SettingsButton tone="quiet" label={t('cancel')} onClick={cancelAuth} />
          </div>
        </>
      ) : (
        <>
          <span
            className={auth.phase === 'error' ? 'set-hk-row__err' : 'set-muted'}
            data-tone={auth.phase === 'error' ? 'bad' : undefined}
          >
            {auth.phase === 'error' ? t(AUTH_ERROR_KEYS[auth.failure]) : t('stScrobbleLastfmHint')}
          </span>
          <SettingsButton
            tone="accent"
            label={t('stScrobbleConnect')}
            disabled={busy}
            onClick={startAuth}
          />
        </>
      )}
    </div>
  );
});

export const ListenbrainzTile = memo(function ListenbrainzTile() {
  const t = useT();
  const lb = useSlice('scrobble.state', (s) => s?.listenbrainz ?? null);
  const [token, setToken] = useState('');
  const busy = useSlice('ui.settings_actions', (a) => a?.scrobble_lb_connecting ?? false);
  const errKind = useSlice('ui.settings_actions', (a) => a?.scrobble_lb_error ?? null);
  const errKey = errKind ? LB_ERROR_KEYS[errKind] : null;
  const profile = lb?.profile ?? null;

  const connect = () => {
    const trimmed = token.trim();
    if (!trimmed || busy) return;
    void rpc('ui.settings_scrobble_lb_connect', { token: trimmed })
      .then((ok) => {
        if (ok) setToken('');
      })
      .catch(() => {});
  };

  const disconnect = () => {
    if (busy) return;
    void rpc('ui.settings_scrobble_action', { action: 'disconnect_listenbrainz' }).catch(() => {});
  };

  return (
    <div className="set-scrobble-tile">
      <div className="set-inline-row" style={{ justifyContent: 'space-between' }}>
        <strong style={{ fontSize: 13.5 }}>ListenBrainz</strong>
        {profile && <SettingsChip tone="ok">{t('stScrobbleConnected')}</SettingsChip>}
      </div>

      {profile ? (
        <>
          <div style={{ fontSize: 13, fontWeight: 500 }}>{profile.name}</div>
          {profile.playcount !== null && (
            <span className="set-muted">
              {t('stScrobbleListens', { count: profile.playcount })}
            </span>
          )}
          <div className="set-inline-row">
            {profile.url && (
              <SettingsButton
                tone="quiet"
                icon={<OpenExternalIcon size={12} />}
                label={t('stScrobbleOpenProfile')}
                onClick={() => void rpc('opener.open_url', { url: profile.url! }).catch(() => {})}
              />
            )}
            <SettingsButton
              tone="danger"
              label={t('stScrobbleDisconnect')}
              disabled={busy}
              onClick={disconnect}
            />
          </div>
        </>
      ) : (
        <>
          <input
            type="password"
            value={token}
            placeholder={t('stScrobbleTokenPlaceholder')}
            className="set-input"
            onChange={(e) => {
              setToken(e.target.value);
              if (errKind) void rpc('ui.settings_scrobble_lb_clear_error').catch(() => {});
            }}
          />
          <span
            className={errKey ? 'set-hk-row__err' : 'set-muted'}
            data-tone={errKey ? 'bad' : undefined}
          >
            {errKey ? t(errKey) : t('stScrobbleTokenHint')}
          </span>
          <div className="set-inline-row">
            <SettingsButton
              tone="accent"
              label={t('stScrobbleConnect')}
              disabled={busy || !token.trim()}
              onClick={connect}
            />
            <SettingsButton
              tone="quiet"
              icon={<OpenExternalIcon size={12} />}
              label={t('stScrobbleGetToken')}
              onClick={() => void rpc('opener.open_url', { url: LB_TOKEN_URL }).catch(() => {})}
            />
          </div>
        </>
      )}
    </div>
  );
});
