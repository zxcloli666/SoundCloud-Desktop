import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { openStar } from '../../star';
import { ActivityIcon, LockIcon, PowerIcon, WifiIcon } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
} from '../primitives';

const NetCheckCard = memo(function NetCheckCard() {
  const t = useT();
  const running = useSlice('netcheck.state', (s) => s?.running ?? false);
  const report = useSlice('netcheck.state', (s) => s?.report ?? null);

  const verdict = running ? 'checking' : (report?.verdict ?? null);
  const tone =
    verdict === 'ok' ? 'ok' : verdict === 'checking' ? 'warn' : verdict ? 'bad' : undefined;

  return (
    <SettingsCard
      title={t('stNetCheckTitle')}
      desc={t('stNetCheckDesc')}
      icon={<ActivityIcon size={17} />}
      action={
        <div className="set-inline-row">
          {report && (
            <SettingsButton
              tone="quiet"
              label={t('sndEqCopy')}
              onClick={() =>
                void rpc('netcheck.report_text', null)
                  .then((txt) => navigator.clipboard?.writeText(txt))
                  .catch(() => {})
              }
            />
          )}
          <SettingsButton
            icon={<ActivityIcon size={13} />}
            label={t('stNetCheckRun')}
            disabled={running}
            onClick={() => void rpc('ui.netcheck_open').catch(() => {})}
          />
        </div>
      }
    >
      <SettingsRow
        title={
          verdict === 'checking'
            ? t('stNetCheckChecking')
            : verdict === 'ok'
              ? t('stNetCheckOk')
              : verdict
                ? verdict
                : t('stNetCheckNever')
        }
      >
        {verdict && <SettingsChip tone={tone}>{verdict}</SettingsChip>}
      </SettingsRow>
    </SettingsCard>
  );
});

const CallProxyCard = memo(function CallProxyCard() {
  const t = useT();
  const available = useSlice('call.state', (c) => c?.available ?? false);
  const enabled = useSlice('call.state', (c) => c?.enabled ?? false);
  const status = useSlice('call.state', (c) => c?.status ?? { kind: 'disabled' as const });
  const isPremium = useSlice('auth.session', (s) => s?.premium ?? false);

  if (!available) return null;

  const locked = enabled && !isPremium;
  const tone =
    status.kind === 'active'
      ? 'ok'
      : status.kind === 'connecting' || status.kind === 'provisioning'
        ? 'warn'
        : status.kind === 'failed'
          ? 'bad'
          : undefined;

  const onToggle = () => {
    if (locked) {
      openStar({ intent: 'buy' });
      return;
    }
    void rpc('call.set_enabled', { enabled: !enabled }).catch(() => {});
  };

  return (
    <SettingsCard
      title={t('stCallTitle')}
      desc={t('stCallDesc')}
      icon={<WifiIcon size={17} />}
      action={
        <SettingsButton
          tone={enabled ? 'default' : 'accent'}
          icon={locked ? <LockIcon size={13} /> : <PowerIcon size={13} />}
          label={enabled ? t('stCallDisable') : t('stCallEnable')}
          onClick={onToggle}
        />
      }
    >
      <SettingsBlock>
        <div className="set-inline-row">
          <span className="set-dot" data-tone={tone} />
          <span style={{ fontSize: 13 }}>{status.kind}</span>
        </div>
        {status.kind === 'failed' && status.error && (
          <p className="set-mono" style={{ color: 'rgb(var(--bad))', marginTop: 6 }}>
            {status.error}
          </p>
        )}
      </SettingsBlock>
    </SettingsCard>
  );
});

export const NetworkTab = memo(function NetworkTab() {
  return (
    <>
      <NetCheckCard />
      <CallProxyCard />
    </>
  );
});
