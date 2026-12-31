import { memo, useEffect, useState } from 'react';
import { APP_LINKS, rpc, useCapabilities, useSlice } from '../../core';
import type { InstallKind } from '../../core/gen/rpc';
import { type MessageKey, useLang, useT } from '../../i18n';
import { openStar } from '../../star';
import {
  CheckIcon,
  FolderIcon,
  OpenExternalIcon,
  RefreshIcon,
  SmartphoneIcon,
  StarIcon,
  Switch,
  WrenchIcon,
} from '../../ui';
import { DesktopOnly } from '../DesktopOnly';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
} from '../primitives';
import { HelpCard } from './HelpCard';

const KIND_LABELS: Record<InstallKind, MessageKey> = {
  nsis: 'stUpdateKindNsis',
  msi: 'stUpdateKindMsi',
  portable: 'stUpdateKindPortable',
  mac_app: 'stUpdateKindMacApp',
  app_image: 'stUpdateKindAppImage',
  deb: 'stUpdateKindDeb',
  rpm: 'stUpdateKindRpm',
  aur: 'stUpdateKindAur',
  flatpak: 'stUpdateKindFlatpak',
  source: 'stUpdateKindSource',
};

function formatTime(epochMs: number, lang: string): string {
  try {
    return new Intl.DateTimeFormat(lang, { hour: '2-digit', minute: '2-digit' }).format(
      new Date(epochMs),
    );
  } catch {
    return new Date(epochMs).toLocaleTimeString();
  }
}

const UpdatesCard = memo(function UpdatesCard() {
  const t = useT();
  const lang = useLang();
  const [version, setVersion] = useState('');
  const phase = useSlice('updater.status', (s) => s?.phase.name ?? 'idle');
  const release = useSlice('updater.status', (s) => s?.release ?? null);
  const kind = useSlice('updater.status', (s) => s?.info.kind ?? null);
  const selfUpdate = useSlice('updater.status', (s) => s?.info.self_update ?? false);
  const checkedAt = useSlice('updater.status', (s) => s?.checked_at ?? null);

  useEffect(() => {
    void rpc('app.info')
      .then((info) => setVersion(info.version))
      .catch(() => {});
  }, []);

  const kindDesc = kind
    ? `${t(KIND_LABELS[kind])} · ${t(selfUpdate ? 'stUpdatesOneClick' : 'stUpdatesManual')}`
    : undefined;

  const chip =
    phase === 'checking' ? (
      <SettingsChip tone="warn">{t('stUpdatesChecking')}</SettingsChip>
    ) : phase === 'error' ? (
      <SettingsChip tone="bad">{t('stUpdatesFailed')}</SettingsChip>
    ) : release ? (
      <SettingsChip tone="accent">
        {t('stUpdatesAvailable')} {release.version}
      </SettingsChip>
    ) : (
      <SettingsChip tone="ok">
        {checkedAt
          ? `${t('stUpdatesUpToDate')} · ${t('stUpdatesCheckedAt', { time: formatTime(checkedAt, lang) })}`
          : t('stUpdatesUpToDate')}
      </SettingsChip>
    );

  return (
    <SettingsCard
      title={t('stUpdatesTitle')}
      desc={t('stUpdatesDesc')}
      icon={<RefreshIcon size={17} />}
      action={
        release ? (
          <SettingsButton
            tone="accent"
            label={t('stUpdatesInstall')}
            onClick={() => void rpc('updater.open').catch(() => {})}
          />
        ) : (
          <SettingsButton
            label={t('stUpdatesCheck')}
            disabled={phase === 'checking'}
            onClick={() => void rpc('ui.settings_check_updates').catch(() => {})}
          />
        )
      }
    >
      <SettingsRow title={`SoundCloud Desktop ${version ? `v${version}` : ''}`} desc={kindDesc}>
        {chip}
      </SettingsRow>
    </SettingsCard>
  );
});

const SupportAndMobileCards = memo(function SupportAndMobileCards() {
  const t = useT();
  const caps = useCapabilities();
  return (
    <>
      <SettingsCard
        title={t('stSupportTitle')}
        desc={t('stSupportDesc')}
        icon={<StarIcon size={17} filled />}
      >
        {caps.payments && (
          <SettingsRow title={t('stStarStatus')} desc={t('stSupportStarDesc')}>
            <SettingsButton
              tone="accent"
              icon={<StarIcon size={14} filled />}
              label={t('stStarStatus')}
              onClick={() => openStar()}
            />
          </SettingsRow>
        )}
        <SettingsRow title="Boosty" desc={t('stSupportDonateDesc')}>
          <SettingsButton
            icon={<OpenExternalIcon size={13} />}
            label="Boosty"
            onClick={() => void rpc('opener.open_url', { url: APP_LINKS.boosty }).catch(() => {})}
          />
        </SettingsRow>
        <SettingsRow title="GitHub" desc="SoundCloud-Desktop">
          <SettingsButton
            icon={<OpenExternalIcon size={13} />}
            label="GitHub"
            onClick={() => void rpc('opener.open_url', { url: APP_LINKS.github }).catch(() => {})}
          />
        </SettingsRow>
      </SettingsCard>

      <SettingsCard title={t('stAndroidTitle')} icon={<SmartphoneIcon size={17} />}>
        <SettingsBlock>
          <div className="set-inline-row">
            <SettingsButton
              label="Android"
              onClick={() =>
                void rpc('opener.open_url', { url: APP_LINKS.android }).catch(() => {})
              }
            />
            <SettingsButton
              label="iOS"
              onClick={() => void rpc('opener.open_url', { url: APP_LINKS.ios }).catch(() => {})}
            />
          </div>
        </SettingsBlock>
      </SettingsCard>
    </>
  );
});

const DiagnosticsCard = memo(function DiagnosticsCard() {
  const t = useT();
  const logDir = useSlice('diag.info', (d) => d?.log_dir ?? '');
  const sendReports = useSlice('settings.core', (s) => s?.send_error_reports ?? true);
  const [copiedLog, setCopiedLog] = useState(false);

  const copyLogDir = () => {
    if (!logDir) return;
    void navigator.clipboard
      ?.writeText(logDir)
      .then(() => {
        setCopiedLog(true);
        window.setTimeout(() => setCopiedLog(false), 1600);
      })
      .catch(() => {});
  };

  return (
    <SettingsCard title={t('stDiagTitle')} desc={t('stDiagDesc')} icon={<WrenchIcon size={17} />}>
      <SettingsRow title={t('stDiagTitle')} desc={logDir || undefined}>
        <div className="set-inline-row">
          <DesktopOnly>
            <SettingsButton
              icon={<FolderIcon size={14} />}
              label={t('stStorageLocOpen')}
              onClick={() => void rpc('diag.open_log_dir').catch(() => {})}
            />
          </DesktopOnly>
          {logDir && (
            <SettingsButton
              tone="quiet"
              icon={copiedLog ? <CheckIcon size={12} /> : undefined}
              label={copiedLog ? t('stObsCopied') : t('sndEqCopy')}
              onClick={copyLogDir}
            />
          )}
        </div>
      </SettingsRow>
      <SettingsRow title={t('stDiagSend')} desc={t('stDiagSendDesc')}>
        <Switch
          checked={sendReports}
          label={t('stDiagSend')}
          onChange={(next) =>
            void rpc('settings.patch', { send_error_reports: next }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});

export const AboutSection = memo(function AboutSection() {
  const caps = useCapabilities();
  return (
    <>
      {caps.updater && (
        <DesktopOnly>
          <UpdatesCard />
        </DesktopOnly>
      )}
      <HelpCard />
      <SupportAndMobileCards />
      <DiagnosticsCard />
    </>
  );
});
