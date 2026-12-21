import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import { type MessageKey, useT } from '../i18n';
import { SettingsButton, SettingsRow } from '../settings/primitives';
import { CircleCheckIcon, LinkIcon, LoaderIcon, TriangleAlertIcon } from '../ui';
import './MobileLink.css';
import './MobileLinkStatus.css';

type Kind = 'off' | 'active' | 'relink' | 'waiting';
type Tone = 'idle' | 'ok' | 'warn' | 'busy';

const KINDS: Record<Kind, { tone: Tone; label: MessageKey; action: MessageKey }> = {
  off: { tone: 'idle', label: 'mlStateOff', action: 'mlLink' },
  active: { tone: 'ok', label: 'mlStateActive', action: 'mlUnlink' },
  relink: { tone: 'warn', label: 'mlStateRelink', action: 'mlRelink' },
  waiting: { tone: 'busy', label: 'mlStateWaiting', action: 'mlShow' },
};

function StateIcon({ kind }: { kind: Kind }) {
  if (kind === 'active') return <CircleCheckIcon size={12} />;
  if (kind === 'relink') return <TriangleAlertIcon size={12} />;
  if (kind === 'waiting') return <LoaderIcon size={12} className="kc-spin" />;
  return <LinkIcon size={12} />;
}

export const MobileAccessRow = memo(function MobileAccessRow() {
  const t = useT();
  const loaded = useSlice('link.mobile', (s) => s?.loaded ?? false);
  const available = useSlice('link.mobile', (s) => s?.available ?? false);
  const linked = useSlice('link.mobile', (s) => s?.linked ?? false);
  const relinkRequired = useSlice('link.mobile', (s) => s?.relink_required ?? false);
  const busy = useSlice('link.mobile', (s) => s?.busy ?? false);
  const running = useSlice('link.phone', (s) =>
    Boolean(
      s?.active &&
        s.phase !== 'completed' &&
        s.phase !== 'mismatch' &&
        s.phase !== 'failed' &&
        s.phase !== 'expired',
    ),
  );
  const minutes = useSlice('link.phone', (s) => s?.minutes ?? 0);

  useEffect(() => {
    if (!loaded) {
      void rpc('link.mobile_refresh').catch(() => {});
    }
  }, [loaded]);

  if (!available) return null;

  const kind: Kind = running ? 'waiting' : !linked ? 'off' : relinkRequired ? 'relink' : 'active';
  const look = KINDS[kind];
  const unlinking = kind === 'active';

  return (
    <SettingsRow
      title={t('mlTitle')}
      desc={running ? t('mlHintMinutes', { count: minutes }) : t('mlDesc')}
    >
      <div className="set-inline-row">
        <span
          data-ui="mobile-access-badge"
          data-state={kind}
          role="status"
          className={`ml-badge ml-tone-${look.tone}`}
        >
          <StateIcon kind={kind} />
          {t(look.label)}
        </span>
        <SettingsButton
          tone={unlinking ? 'default' : 'accent'}
          disabled={busy}
          label={t(look.action)}
          onClick={() =>
            void rpc(unlinking ? 'link.mobile_unlink' : 'link.phone_open').catch(() => {})
          }
        />
      </div>
    </SettingsRow>
  );
});
