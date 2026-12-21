import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatPublicGate } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { BanIcon, ClockIcon, RefreshIcon, ShieldIcon, TriangleAlertIcon } from '../../ui';
import { formatSoonTime } from '../format';

export const PublicGate = memo(function PublicGate({ gate }: { gate: ChatPublicGate }) {
  const t = useT();
  const lang = useLang();
  const gateUntil = useSlice('ui.chat_thread_clock', (c) => c?.public_gate_until ?? null);

  if (gate.kind === 'muted') {
    const untilText = gateUntil ? formatSoonTime(gateUntil, lang) : '';
    return (
      <div data-ui="chat-public-gate" data-kind="muted" className="ch-th-state">
        <span className="ch-th-state__ico">
          <ClockIcon size={24} />
        </span>
        <p className="ch-th-state__title">{t('chPubGateRestricted')}</p>
        {untilText && (
          <p className="ch-th-state__text">{t('chPubMutedUntil', { time: untilText })}</p>
        )}
      </div>
    );
  }

  if (gate.kind === 'off') {
    return (
      <div data-ui="chat-public-gate" data-kind="off" className="ch-th-state">
        <span className="ch-th-state__ico">
          <ShieldIcon size={24} />
        </span>
        <p className="ch-th-state__title">{t('chPubGateOff')}</p>
        <p className="ch-th-state__text">{t('chPubGateOffHint')}</p>
      </div>
    );
  }

  return (
    <div data-ui="chat-public-gate" data-kind="failed" className="ch-th-state">
      <span className="ch-th-state__ico">
        <TriangleAlertIcon size={24} />
      </span>
      <p className="ch-th-state__text">{t('chPubGateFailed')}</p>
      <button
        type="button"
        onClick={() => void rpc('chat.public_open').catch(() => {})}
        className="ch-btn ch-btn--accent"
      >
        <RefreshIcon size={13} />
        <span>{t('chThRetry')}</span>
      </button>
    </div>
  );
});

export const PublicSanctionBar = memo(function PublicSanctionBar({
  banned,
  mutedUntil,
  reason,
}: {
  banned: boolean;
  mutedUntil: number | null;
  reason: string | null;
}) {
  const t = useT();
  const lang = useLang();
  const muteLeftS = useSlice('ui.chat_thread_clock', (c) => c?.public_mute_left_s ?? 0);
  const muteProgressMilli = useSlice(
    'ui.chat_thread_clock',
    (c) => c?.public_mute_progress_milli ?? 0,
  );
  const muteSoon = useSlice('ui.chat_thread_clock', (c) => c?.public_mute_until ?? null);

  if (banned) {
    return (
      <div data-ui="chat-public-sanction" data-kind="banned" className="ch-sanc-bar is-banned">
        <BanIcon size={16} />
        <div className="ch-sanc-bar__copy">
          <span className="ch-sanc-bar__title">{t('chPubBannedTitle')}</span>
          <span className="ch-sanc-bar__sub">{t('chPubBannedHint')}</span>
        </div>
      </div>
    );
  }

  if (!mutedUntil || muteLeftS <= 0) return null;

  const r = 11;
  const c = 2 * Math.PI * r;
  const frac = Math.max(0, Math.min(1, muteProgressMilli / 1000));
  const untilLabel = muteSoon ? formatSoonTime(muteSoon, lang) : '';

  return (
    <div data-ui="chat-public-sanction" data-kind="muted" className="ch-sanc-bar is-muted">
      <svg width="28" height="28" viewBox="0 0 28 28" aria-hidden="true" className="ch-sanc-ring">
        <circle cx="14" cy="14" r={r} className="ch-ring__track" />
        <circle
          cx="14"
          cy="14"
          r={r}
          className="ch-ring__fill"
          strokeDasharray={c}
          strokeDashoffset={c * (1 - frac)}
        />
      </svg>
      <div className="ch-sanc-bar__copy">
        <span className="ch-sanc-bar__title">{t('chPubMutedTitle')}</span>
        <span data-ui="chat-public-mute-reason" className="ch-sanc-bar__sub">
          {untilLabel ? t('chPubMutedUntil', { time: untilLabel }) : ''}
          {reason ? (untilLabel ? ` · ${reason}` : reason) : ''}
        </span>
      </div>
    </div>
  );
});
