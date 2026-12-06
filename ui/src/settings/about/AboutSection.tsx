import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { navigate } from '../../router';
import {
  ActivityIcon,
  FolderIcon,
  InfoCircleIcon,
  RefreshIcon,
  SmartphoneIcon,
  StarIcon,
  Switch,
  WrenchIcon,
} from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
} from '../primitives';

const LINKS = {
  errors: 'https://docs.scnative.dev/errors',
  discord: 'https://discord.gg/scnative',
  telegram: 'https://t.me/scnative',
  boosty: 'https://boosty.to/scnative',
  android: 'https://scnative.dev/android',
  ios: 'https://scnative.dev/ios',
};

const UpdatesCard = memo(function UpdatesCard() {
  const t = useT();
  const [version, setVersion] = useState('');
  const phase = useSlice('updater.status', (s) => s?.phase.name ?? 'idle');
  const release = useSlice('updater.status', (s) => s?.release ?? null);
  const kind = useSlice('updater.status', (s) => s?.info.kind ?? '');

  useEffect(() => {
    void rpc('app.info')
      .then((info) => setVersion(info.version))
      .catch(() => {});
  }, []);

  return (
    <SettingsCard
      title={t('stUpdatesTitle')}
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
            onClick={() => void rpc('updater.check').catch(() => {})}
          />
        )
      }
    >
      <SettingsRow
        title={`SoundCloud Desktop ${version ? `v${version}` : ''}`}
        desc={kind || undefined}
      >
        <SettingsChip tone={release ? 'accent' : 'ok'}>
          {release ? `${t('stUpdatesAvailable')} ${release.version}` : t('stUpdatesUpToDate')}
        </SettingsChip>
      </SettingsRow>
    </SettingsCard>
  );
});

const HelpCard = memo(function HelpCard() {
  const t = useT();
  const [sending, setSending] = useState(false);

  const sendReport = () => {
    setSending(true);
    void rpc('diag.send_report', { trigger: 'manual' })
      .catch(() => {})
      .finally(() => setSending(false));
  };

  return (
    <SettingsCard title={t('stHelpTitle')} icon={<InfoCircleIcon size={17} />}>
      <SettingsBlock>
        <div className="set-inline-row">
          <SettingsButton
            icon={<ActivityIcon size={14} />}
            label={t('stNetCheckRun')}
            onClick={() => void rpc('ui.netcheck_open').catch(() => {})}
          />
          <SettingsButton label={t('stDiagSendReport')} disabled={sending} onClick={sendReport} />
          <SettingsButton
            label={t('stDiagReveal')}
            onClick={() => void rpc('diag.reveal_log').catch(() => {})}
          />
          <SettingsButton
            tone="quiet"
            label="Discord"
            onClick={() => void rpc('opener.open_url', { url: LINKS.discord }).catch(() => {})}
          />
          <SettingsButton
            tone="quiet"
            label="Telegram"
            onClick={() => void rpc('opener.open_url', { url: LINKS.telegram }).catch(() => {})}
          />
        </div>
      </SettingsBlock>
    </SettingsCard>
  );
});

const SupportAndMobileCards = memo(function SupportAndMobileCards() {
  const t = useT();
  return (
    <>
      <SettingsCard title={t('stSupportTitle')} icon={<StarIcon size={17} filled />}>
        <SettingsBlock>
          <div className="set-inline-row">
            <SettingsButton
              tone="accent"
              icon={<StarIcon size={14} filled />}
              label={t('stStarStatus')}
              onClick={() => navigate('/star')}
            />
            <SettingsButton
              label="Boosty"
              onClick={() => void rpc('opener.open_url', { url: LINKS.boosty }).catch(() => {})}
            />
          </div>
        </SettingsBlock>
      </SettingsCard>

      <SettingsCard title={t('stAndroidTitle')} icon={<SmartphoneIcon size={17} />}>
        <SettingsBlock>
          <div className="set-inline-row">
            <SettingsButton
              label="Android"
              onClick={() => void rpc('opener.open_url', { url: LINKS.android }).catch(() => {})}
            />
            <SettingsButton
              label="iOS"
              onClick={() => void rpc('opener.open_url', { url: LINKS.ios }).catch(() => {})}
            />
          </div>
        </SettingsBlock>
      </SettingsCard>
    </>
  );
});

const DiagnosticsCard = memo(function DiagnosticsCard() {
  const t = useT();
  const logDir = useSlice('diag.info', (d) => d?.logDir ?? '');
  const sendReports = useSlice('settings.core', (s) => s?.sendErrorReports ?? true);

  return (
    <SettingsCard title={t('stDiagTitle')} desc={t('stDiagDesc')} icon={<WrenchIcon size={17} />}>
      <SettingsRow title={t('stDiagTitle')} desc={logDir || undefined}>
        <div className="set-inline-row">
          <SettingsButton
            icon={<FolderIcon size={14} />}
            label={t('stStorageLocOpen')}
            onClick={() => void rpc('diag.open_log_dir').catch(() => {})}
          />
          {logDir && (
            <SettingsButton
              tone="quiet"
              label={t('sndEqCopy')}
              onClick={() => void navigator.clipboard?.writeText(logDir)}
            />
          )}
        </div>
      </SettingsRow>
      <SettingsRow title={t('stDiagSend')} desc={t('stDiagSendDesc')}>
        <Switch
          checked={sendReports}
          label={t('stDiagSend')}
          onChange={(next) =>
            void rpc('settings.patch', { sendErrorReports: next }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});

export const AboutSection = memo(function AboutSection() {
  return (
    <>
      <UpdatesCard />
      <HelpCard />
      <SupportAndMobileCards />
      <DiagnosticsCard />
    </>
  );
});
