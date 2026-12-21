import { memo, type ReactNode, useEffect, useState } from 'react';
import type {
  ChatCountdownView,
  ChatDeviceActionKind,
  ChatDeviceHint,
  ChatDeviceRowView,
} from '../core/gen/rpc';
import { useLang, useT } from '../i18n';
import { Button, CircleCheckIcon, LoaderIcon, PowerIcon, ShieldAlertIcon, TrashIcon } from '../ui';
import { DeviceFacts, DeviceGlyph } from './DeviceGlyph';
import { formatExactTime, formatRelativeTime, formatSpanParts } from './format';

const ARMED_MS = 4000;

const ArmedButton = memo(function ArmedButton({
  icon,
  label,
  armedLabel,
  busy,
  disabled,
  title,
  onConfirm,
}: {
  icon: ReactNode;
  label: string;
  armedLabel: string;
  busy?: boolean;
  disabled?: boolean;
  title?: string;
  onConfirm: () => void;
}) {
  const [armed, setArmed] = useState(false);

  useEffect(() => {
    if (!armed) return;
    const timer = window.setTimeout(() => setArmed(false), ARMED_MS);
    return () => window.clearTimeout(timer);
  }, [armed]);

  const click = () => {
    if (!armed) {
      setArmed(true);
      return;
    }
    setArmed(false);
    onConfirm();
  };

  return (
    <span title={title}>
      <Button
        variant={armed ? 'danger' : 'default'}
        size="xs"
        disabled={disabled || busy}
        icon={busy ? <LoaderIcon size={12} /> : icon}
        onClick={click}
      >
        {armed ? armedLabel : label}
      </Button>
    </span>
  );
});

function hintText(
  hint: ChatDeviceHint | null,
  young: ChatCountdownView | null,
  t: ReturnType<typeof useT>,
): string | undefined {
  if (!hint) return undefined;
  if (hint === 'too_young' && young) {
    return t('chDevListLockedFor', { span: formatSpanParts(t, young.parts) });
  }
  return t('chDevListOlderOnly');
}

export const DeviceRow = memo(function DeviceRow({
  row,
  young,
  busy,
  locked,
  onRun,
}: {
  row: ChatDeviceRowView;
  young: ChatCountdownView | null;
  busy: ChatDeviceActionKind | null;
  locked: boolean;
  onRun: (id: string, kind: ChatDeviceActionKind, isCurrent: boolean) => void;
}) {
  const t = useT();
  const lang = useLang();
  const { device, waiting } = row;
  const revoked = device.status === 'revoked';
  const seen = formatRelativeTime(t, lang, row.seen);

  const removeBtn = (
    <ArmedButton
      icon={<TrashIcon size={12} />}
      label={t('chDevListRemove')}
      armedLabel={t('chDevListRemoveSure')}
      busy={busy === 'remove'}
      disabled={locked || !device.actions.remove}
      title={hintText(row.remove_hint, young, t)}
      onConfirm={() => onRun(device.id, 'remove', false)}
    />
  );

  return (
    <div className={revoked ? 'ch-dev-row is-revoked' : 'ch-dev-row'}>
      <DeviceGlyph
        device={device}
        waiting={waiting}
        progress={row.progress_milli / 1000}
        size={44}
        title={t('chDevListAdded', { at: formatExactTime(lang, device.created_at) })}
      />
      <div className="ch-dev-row__info">
        <div className="ch-dev-row__top">
          <span title={device.name} className="ch-dev-row__name">
            {device.name}
          </span>
          {device.current && (
            <span className="ch-dev-tag ch-dev-tag--accent">{t('chDevListCurrent')}</span>
          )}
          {waiting && !device.current && (
            <span className="ch-dev-tag ch-dev-tag--wait">{t('chDevListWaiting')}</span>
          )}
          {revoked && <span className="ch-dev-tag ch-dev-tag--rose">{t('chDevListRevoked')}</span>}
        </div>
        <DeviceFacts device={device} time={seen} />
      </div>
      <div style={{ marginLeft: 'auto', display: 'flex', alignItems: 'center', gap: 6 }}>
        {revoked ? null : device.current ? (
          <ArmedButton
            icon={<PowerIcon size={12} />}
            label={t('chDevListLogout')}
            armedLabel={t('chDevListLogoutSure')}
            busy={busy === 'remove'}
            disabled={locked}
            onConfirm={() => onRun(device.id, 'remove', true)}
          />
        ) : !waiting ? (
          removeBtn
        ) : (
          <>
            <span title={hintText(row.confirm_hint, young, t)}>
              <Button
                variant="primary"
                size="xs"
                disabled={locked || !device.actions.confirm}
                icon={busy === 'confirm' ? <LoaderIcon size={12} /> : <CircleCheckIcon size={12} />}
                onClick={() => onRun(device.id, 'confirm', false)}
              >
                {t('chDevAlertConfirm')}
              </Button>
            </span>
            {device.actions.not_me ? (
              <Button
                variant="danger"
                size="xs"
                disabled={locked}
                icon={busy === 'not_me' ? <LoaderIcon size={12} /> : <ShieldAlertIcon size={12} />}
                onClick={() => onRun(device.id, 'not_me', false)}
              >
                {t('chDevAlertNotMe')}
              </Button>
            ) : (
              removeBtn
            )}
          </>
        )}
      </div>
    </div>
  );
});
