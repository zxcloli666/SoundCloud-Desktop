import { memo } from 'react';
import { ProviderGlyph } from '../../auth/ProviderGlyphs';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { GoPlusUqRow, MobileAccessRow } from '../../mobile-link';
import { SyncStatusRow } from '../../sync';
import { SettingsButton, SettingsChip } from '../primitives';

export const SoundCloudCard = memo(function SoundCloudCard() {
  const t = useT();
  const account = useSlice('auth.account', (a) => a);
  const provPhase = useSlice('login.provider', (p) => p?.phase ?? 'idle');
  const provName = useSlice('login.provider', (p) => p?.provider ?? null);

  const loaded = account?.loaded ?? false;
  const connected = loaded ? (account?.sc_connected ?? true) : true;
  const scUsername = account?.sc_username ?? null;
  const connecting =
    provName === 'soundcloud' && (provPhase === 'starting' || provPhase === 'waiting');

  return (
    <div data-ui="settings-row" className="set-row acc-sc-wrap">
      <div
        className="acc-sc-box"
        data-ui="account-soundcloud-card"
        data-connected={connected ? 'true' : 'false'}
      >
        <div className="acc-sc-head">
          <div className="acc-sc-id">
            <span className="acc-sc-ic">
              <ProviderGlyph provider="soundcloud" size={18} />
            </span>
            <div style={{ minWidth: 0 }}>
              <div className="acc-sc-title">SoundCloud</div>
              <div className="acc-sc-sub">
                {connected
                  ? scUsername
                    ? `soundcloud.com · ${scUsername}`
                    : t('accScConnectedSub')
                  : t('accScCloudOnly')}
              </div>
            </div>
          </div>
          <div className="set-inline-row">
            <SettingsChip tone={connected ? 'ok' : undefined}>
              {connected ? t('accScConnected') : t('accScNotConnected')}
            </SettingsChip>
            {!connected && (
              <SettingsButton
                tone="accent"
                disabled={connecting}
                label={connecting ? t('auSigningIn') : t('accScConnectBtn')}
                onClick={() => void rpc('link.connect_soundcloud').catch(() => {})}
              />
            )}
          </div>
        </div>

        {connected ? (
          <div className="acc-sc-nested">
            <SyncStatusRow />
            <MobileAccessRow />
            <GoPlusUqRow />
          </div>
        ) : (
          <div className="acc-sc-chips">
            <span className="acc-sc-chip">{t('accScPerkSync')}</span>
            <span className="acc-sc-chip">{t('accScPerkUpload')}</span>
            <span className="acc-sc-chip">{t('accScPerkGoPlus')}</span>
          </div>
        )}
      </div>
    </div>
  );
});
