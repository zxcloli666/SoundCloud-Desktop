import { Fragment, memo } from 'react';
import { usePageVisible, useSlice } from '../core';
import type { DeviceLimit } from '../core/gen/rpc';
import { type MessageKey, useLang, useT } from '../i18n';
import { ChevronRightIcon, HourglassIcon, MonitorSmartphoneIcon } from '../ui';
import { DeviceLimitBars } from './DevicesCard';
import { formatSoonTime } from './format';

const DEVICES_PATH: ReadonlyArray<MessageKey> = ['navSettings', 'chSetTitle', 'chDevListTitle'];

export const SignInLimitCard = memo(function SignInLimitCard({ limit }: { limit: DeviceLimit }) {
  const t = useT();
  const lang = useLang();
  const visible = usePageVisible();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const soon = useSlice('ui.chat_shell', (s) => s?.device_limit_soon ?? null);

  return (
    <div data-ui="chat-sign-in-limit" data-kind={limit.kind} className="ch-card">
      {visible && perf === 'beauty' && (
        <div
          aria-hidden="true"
          className="ch-card__bloom"
          style={{
            background: 'radial-gradient(ellipse, rgb(var(--warn) / 0.16) 0%, transparent 70%)',
          }}
        />
      )}
      <div className="ch-card__body">
        <div className="ch-card__ico ch-card__ico--warn">
          {limit.kind === 'cap' ? <MonitorSmartphoneIcon size={20} /> : <HourglassIcon size={20} />}
        </div>
        {limit.kind === 'cap' ? (
          <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 10 }}>
            <p className="ch-card__title">{t('chLimCapTitle', { count: limit.devices_max })}</p>
            <DeviceLimitBars used={limit.devices_max} max={limit.devices_max} />
            <p className="ch-card__sub">{t('chLimCapRemove')}</p>
            <p data-ui="chat-sign-in-limit-path" className="ch-card__path">
              {DEVICES_PATH.map((key, idx) => (
                <Fragment key={key}>
                  {idx > 0 && <ChevronRightIcon size={12} />}
                  <span>{t(key)}</span>
                </Fragment>
              ))}
            </p>
          </div>
        ) : (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
            <p className="ch-card__title">{t('chLimTitle')}</p>
            {soon && (
              <p className="ch-card__sub" style={{ fontVariantNumeric: 'tabular-nums' }}>
                {t('chLimOpens', {
                  time: formatSoonTime(soon, lang).replace(/ /g, '\u00a0'),
                })}
              </p>
            )}
          </div>
        )}
        <div role="status" className="ch-card__status">
          <span aria-hidden="true" className="ch-card__dot" />
          <span>{t('chLimTrying')}</span>
        </div>
      </div>
    </div>
  );
});
