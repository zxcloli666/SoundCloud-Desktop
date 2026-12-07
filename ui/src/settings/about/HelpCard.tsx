import { memo, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useLang, useT } from '../../i18n';
import {
  ActivityIcon,
  CheckIcon,
  FolderIcon,
  InfoCircleIcon,
  LifeBuoyIcon,
  MessageCircleIcon,
  OpenExternalIcon,
} from '../../ui';
import { SettingsButton, SettingsCard, SettingsRow } from '../primitives';

const LINKS = {
  errorsEn: 'https://docs.scnative.dev/errors',
  errorsRu: 'https://docs.scnative.dev/ru/errors',
  discord: 'https://discord.gg/scnative',
  telegram: 'https://t.me/scnative',
};

export const HelpCard = memo(function HelpCard() {
  const t = useT();
  const lang = useLang();
  const sending = useSlice('ui.settings_actions', (a) => a?.reportSending ?? false);
  const report = useSlice('ui.settings_actions', (a) => a?.reportResult ?? null);
  const failed = useSlice('ui.settings_actions', (a) => a?.reportFailed ?? false);
  const [copied, setCopied] = useState(false);
  const autoCopiedRef = useRef<string | null>(null);

  useEffect(() => {
    if (report?.kind === 'code' && report.code !== autoCopiedRef.current) {
      autoCopiedRef.current = report.code;
      void navigator.clipboard?.writeText(report.code).catch(() => {});
      setCopied(true);
      const id = window.setTimeout(() => setCopied(false), 1800);
      return () => window.clearTimeout(id);
    }
  }, [report]);

  const errorsUrl = lang === 'ru' ? LINKS.errorsRu : LINKS.errorsEn;

  const sendReport = () => {
    if (sending) return;
    void rpc('ui.settings_send_report').catch(() => {});
  };

  return (
    <SettingsCard
      title={t('stHelpTitle')}
      desc={t('stHelpDesc')}
      icon={<InfoCircleIcon size={17} />}
    >
      <SettingsRow title={t('stHelpErrors')} desc={t('stHelpErrorsDesc')}>
        <SettingsButton
          icon={<OpenExternalIcon size={13} />}
          label={t('stHelpErrorsOpen')}
          onClick={() => void rpc('opener.open_url', { url: errorsUrl }).catch(() => {})}
        />
      </SettingsRow>
      <SettingsRow title={t('stNetCheckTitle')} desc={t('stHelpNetCheckDesc')}>
        <SettingsButton
          icon={<ActivityIcon size={13} />}
          label={t('stNetCheckRun')}
          onClick={() => void rpc('ui.netcheck_open').catch(() => {})}
        />
      </SettingsRow>
      <SettingsRow
        title={t('stDiagReport')}
        desc={t('stHelpReportDesc')}
        stacked={Boolean(report || failed)}
      >
        {report?.kind === 'code' ? (
          <div className="set-report-card">
            <div className="set-inline-row" style={{ justifyContent: 'space-between' }}>
              <span
                className="set-mono"
                style={{ fontSize: 16, fontWeight: 700, color: 'var(--color-accent)' }}
              >
                {report.code}
              </span>
              <div className="set-inline-row">
                <SettingsButton
                  icon={copied ? <CheckIcon size={13} /> : undefined}
                  label={copied ? t('stObsCopied') : t('sndEqCopy')}
                  onClick={() => {
                    void navigator.clipboard?.writeText(report.code).catch(() => {});
                    setCopied(true);
                    window.setTimeout(() => setCopied(false), 1800);
                  }}
                />
                <SettingsButton
                  tone="accent"
                  icon={<MessageCircleIcon size={13} />}
                  label={t('dgOpenDiscord')}
                  onClick={() =>
                    void rpc('opener.open_url', { url: LINKS.discord }).catch(() => {})
                  }
                />
              </div>
            </div>
          </div>
        ) : report?.kind === 'file' ? (
          <div className="set-report-card">
            <code className="set-mono set-truncate">{report.file}</code>
            <div className="set-inline-row" style={{ justifyContent: 'space-between' }}>
              <span className="set-muted">{t('dgAttach')}</span>
              <SettingsButton
                icon={<FolderIcon size={13} />}
                label={t('dgReveal')}
                onClick={() => void rpc('diag.reveal_report').catch(() => {})}
              />
            </div>
          </div>
        ) : (
          <div className="set-inline-row">
            <SettingsButton
              icon={<LifeBuoyIcon size={13} />}
              label={sending ? t('dgSending') : t('stDiagSendReport')}
              disabled={sending}
              onClick={sendReport}
            />
            {failed && (
              <span className="set-hk-row__err" data-tone="bad">
                {t('stHelpReportFailed')}
              </span>
            )}
          </div>
        )}
      </SettingsRow>
      <SettingsRow title={t('stHelpLog')} desc={t('stHelpLogDesc')}>
        <SettingsButton
          icon={<FolderIcon size={13} />}
          label={t('stDiagReveal')}
          onClick={() => void rpc('diag.reveal_log').catch(() => {})}
        />
      </SettingsRow>
      <SettingsRow title="Discord" desc={t('stHelpDiscordDesc')}>
        <SettingsButton
          tone="quiet"
          icon={<OpenExternalIcon size={13} />}
          label="Discord"
          onClick={() => void rpc('opener.open_url', { url: LINKS.discord }).catch(() => {})}
        />
      </SettingsRow>
      <SettingsRow title="Telegram" desc={t('stHelpTelegramDesc')}>
        <SettingsButton
          tone="quiet"
          icon={<OpenExternalIcon size={13} />}
          label="Telegram"
          onClick={() => void rpc('opener.open_url', { url: LINKS.telegram }).catch(() => {})}
        />
      </SettingsRow>
    </SettingsCard>
  );
});
