import { memo, useState } from 'react';
import { rpc, useCapabilities, useSlice } from '../../core';
import type { CallStatus } from '../../core/gen/rpc';
import { type MessageKey, useLang, useT } from '../../i18n';
import { VerdictIcon } from '../../net-check/VerdictIcon';
import { openStar } from '../../star';
import { ActivityIcon, LoaderIcon, LockIcon, PowerIcon, UsersIcon, usePerfGates } from '../../ui';
import { SettingsBlock, SettingsButton, SettingsCard } from '../primitives';
import { CallMesh } from './CallMesh';
import './AdvancedCards.css';

const CALL_STATUS_KEYS: Record<CallStatus['kind'], MessageKey> = {
  disabled: 'stCallStatusDisabled',
  connecting: 'stCallStatusConnecting',
  provisioning: 'stCallStatusProvisioning',
  active: 'stCallStatusActive',
  failed: 'stCallStatusFailed',
};

function formatCheckedTime(ms: number, lang: string): string {
  try {
    return new Intl.DateTimeFormat(lang, {
      day: 'numeric',
      month: 'short',
      hour: '2-digit',
      minute: '2-digit',
    }).format(new Date(ms));
  } catch {
    return new Date(ms).toLocaleTimeString();
  }
}

const NetCheckCard = memo(function NetCheckCard() {
  const t = useT();
  const lang = useLang();
  const running = useSlice('ui.netcheck', (s) => s?.running ?? false);
  const hasReport = useSlice('ui.netcheck', (s) => s?.has_report ?? false);
  const settled = useSlice('ui.netcheck', (s) => s?.settled ?? false);
  const verdict = useSlice('ui.netcheck', (s) => s?.verdict ?? 'checking');
  const title = useSlice('ui.netcheck', (s) => s?.title ?? '');
  const checkedAtMs = useSlice('ui.netcheck', (s) => s?.checked_at_ms ?? null);

  const showResult = running || hasReport;
  const displayTitle = running
    ? t('stNetCheckChecking')
    : hasReport && title
      ? title
      : t('stNetCheckNever');

  return (
    <SettingsCard
      title={t('stNetCheckTitle')}
      desc={t('stNetCheckDesc')}
      icon={<ActivityIcon size={17} />}
      action={
        <div className="set-inline-row">
          {hasReport && (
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
      <div className="set-row set-net-row">
        {showResult && <VerdictIcon verdict={verdict} size={14} />}
        <span className="set-net-row__title">{displayTitle}</span>
        {!running && settled && checkedAtMs !== null && (
          <span className="set-net-row__time">
            {t('ncCheckedAt', { time: formatCheckedTime(checkedAtMs, lang) })}
          </span>
        )}
      </div>
    </SettingsCard>
  );
});

const CallProxyCard = memo(function CallProxyCard() {
  const t = useT();
  const perf = usePerfGates();
  const state = useSlice('call.state', (c) => c);
  const isPremium = useSlice('auth.session', (s) => s?.premium ?? false);
  const [busy, setBusy] = useState(false);

  if (!state) return null;

  const { enabled, status } = state;
  const live = status.kind === 'active';
  const working = status.kind === 'connecting' || status.kind === 'provisioning';
  const locked = enabled && !isPremium;
  const tone = live ? 'ok' : working ? 'warn' : status.kind === 'failed' ? 'bad' : undefined;

  const onToggle = () => {
    if (busy) return;
    if (locked) {
      openStar({ intent: 'buy' });
      return;
    }
    setBusy(true);
    void rpc('call.set_enabled', { enabled: !enabled })
      .catch(() => {})
      .finally(() => setBusy(false));
  };

  return (
    <SettingsCard
      title={t('stCallTitle')}
      desc={t('stCallDesc')}
      icon={<UsersIcon size={17} />}
      action={
        <SettingsButton
          tone={enabled ? 'default' : 'accent'}
          disabled={busy}
          pressed={enabled}
          icon={
            busy ? (
              <LoaderIcon size={13} className="ap-spin" />
            ) : locked ? (
              <LockIcon size={13} />
            ) : (
              <PowerIcon size={13} />
            )
          }
          label={enabled ? t('stCallDisable') : t('stCallEnable')}
          onClick={onToggle}
        />
      }
    >
      <SettingsBlock>
        <div className="set-call-stage" data-tone={tone} data-live={live ? 'true' : undefined}>
          <div aria-hidden="true" className="set-call-glow" />
          <CallMesh
            lit={live || working}
            animate={perf.canvasAllowed && (live || working)}
            glow={perf.glow}
          />
          <span className="set-call-pill">
            <span
              className={perf.canvasAllowed && working ? 'set-call-dot is-pulse' : 'set-call-dot'}
            />
            {t(CALL_STATUS_KEYS[status.kind])}
          </span>
        </div>
        {status.kind === 'failed' && status.error && (
          <p className="set-call-error" title={status.error}>
            {status.error}
          </p>
        )}
      </SettingsBlock>
    </SettingsCard>
  );
});

export const NetworkTab = memo(function NetworkTab() {
  const caps = useCapabilities();
  return (
    <>
      <NetCheckCard />
      {caps.call_proxy && <CallProxyCard />}
    </>
  );
});
