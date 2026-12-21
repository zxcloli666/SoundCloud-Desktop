import { memo } from 'react';
import { useSlice } from '../core';
import { useLang, useT } from '../i18n';
import { HistoryRing, platformIcon } from './DeviceGlyph';
import { formatExactTime, formatSpanPart, formatSpanParts } from './format';

export const HistoryLockedBanner = memo(function HistoryLockedBanner() {
  const t = useT();
  const lang = useLang();
  const locked = useSlice('ui.chat_devices', (d) => d?.history_locked ?? null);

  if (!locked || locked.countdown.expired) return null;
  const { countdown } = locked;
  const span = formatSpanParts(t, countdown.parts);

  return (
    <div role="status" className="ch-banner">
      <HistoryRing
        size={42}
        stroke={2.5}
        tone="wait"
        progress={countdown.progress_milli / 1000}
        title={formatExactTime(lang, locked.unlocks_at)}
      >
        <span style={{ fontSize: 10.5, fontWeight: 600, fontVariantNumeric: 'tabular-nums' }}>
          {formatSpanPart(t, countdown.short)}
        </span>
      </HistoryRing>
      <div style={{ minWidth: 0, flex: 1 }}>
        <p style={{ margin: 0, fontSize: 12.5, lineHeight: 1.35, color: 'rgb(var(--ink) / 0.78)' }}>
          {locked.alone ? t('chDevBannerAlone', { span }) : t('chDevBannerTitle')}
        </p>
        {!locked.alone && (
          <div
            style={{
              marginTop: 6,
              display: 'flex',
              flexWrap: 'wrap',
              alignItems: 'center',
              gap: 8,
              fontSize: 11.5,
              color: 'rgb(var(--ink) / 0.45)',
            }}
          >
            {locked.confirmers.length > 0 && (
              <span style={{ display: 'inline-flex', gap: 4 }}>
                {locked.confirmers.map((item) => (
                  <span
                    key={item.id}
                    title={item.name}
                    style={{
                      display: 'inline-flex',
                      width: 24,
                      height: 24,
                      alignItems: 'center',
                      justifyContent: 'center',
                      borderRadius: 999,
                      border: '1px solid rgb(var(--ink) / 0.1)',
                      background: 'rgb(var(--surface-hi))',
                      color: 'rgb(var(--ink) / 0.7)',
                    }}
                  >
                    {platformIcon(item.platform, 12)}
                  </span>
                ))}
              </span>
            )}
            <span>{t('chDevBannerOrIn', { span })}</span>
          </div>
        )}
      </div>
    </div>
  );
});
