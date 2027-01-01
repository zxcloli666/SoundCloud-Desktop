import { memo, useEffect } from 'react';
import { rpc, useCapabilities, useSlice } from '../../core';
import type { ImportSyncEntry } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { ImportSourceIcon, ImportSyncStatus } from '../../import';
import { DownloadIcon, LockIcon, Switch, SyncIcon } from '../../ui';
import { DesktopOnly } from '../DesktopOnly';
import { SettingsBlock, SettingsButton, SettingsCard, SettingsRow } from '../primitives';
import { DiscordCard } from './DiscordCard';
import { ObsCard } from './ObsCard';
import { ScrobbleCard } from './ScrobbleCard';

const EMPTY_SYNC: ImportSyncEntry[] = [];

const ImportCard = memo(function ImportCard() {
  const t = useT();
  return (
    <SettingsCard
      title={t('stImportTitle')}
      desc={t('impOpenButton')}
      icon={<DownloadIcon size={17} />}
      action={
        <SettingsButton
          tone="accent"
          label={t('impOpenView')}
          onClick={() => void rpc('import.open_dialog', null).catch(() => {})}
        />
      }
    />
  );
});

const ImportSyncCard = memo(function ImportSyncCard() {
  const t = useT();
  const entries = useSlice('import.sync', (s) => s?.entries ?? EMPTY_SYNC);
  const ymConnected = useSlice('import.sync', (s) => s?.ym_connected ?? false);
  const premium = useSlice('import.sync', (s) => s?.premium ?? false);

  useEffect(() => {
    return () => {
      void rpc('import.sync_acknowledge').catch(() => {});
    };
  }, []);

  return (
    <SettingsCard title={t('impSyncTitle')} icon={<SyncIcon size={17} />}>
      {entries.length === 0 && (
        <SettingsBlock>
          <p className="set-muted" style={{ margin: 0 }}>
            {t('impSyncEmpty')}
          </p>
        </SettingsBlock>
      )}
      {entries.map((entry) => (
        <SettingsRow
          key={entry.id}
          title={
            <span className="set-inline-row">
              <ImportSourceIcon kind={entry.kind} size={14} />
              <span>{entry.title}</span>
            </span>
          }
          desc={<ImportSyncStatus entry={entry} />}
        >
          {premium || entry.enabled ? (
            <Switch
              checked={entry.enabled}
              label={entry.title}
              onChange={(next) =>
                void rpc(next ? 'import.sync_resume' : 'import.sync_disable', {
                  id: entry.id,
                }).catch(() => {})
              }
            />
          ) : (
            <span className="imp-lock-pill" aria-hidden="true">
              <LockIcon size={11} />
            </span>
          )}
        </SettingsRow>
      ))}
      {ymConnected && (
        <SettingsRow title={t('impSyncYmConnected')}>
          <SettingsButton
            tone="danger"
            label={t('impSyncDisconnectYm')}
            onClick={() => void rpc('import.sync_disconnect_ym').catch(() => {})}
          />
        </SettingsRow>
      )}
    </SettingsCard>
  );
});

export const IntegrationsTab = memo(function IntegrationsTab() {
  const caps = useCapabilities();
  return (
    <>
      <DesktopOnly>
        {caps.discord && <DiscordCard />}
        {caps.obs && <ObsCard />}
      </DesktopOnly>
      <ScrobbleCard />
      <ImportCard />
      <ImportSyncCard />
    </>
  );
});
