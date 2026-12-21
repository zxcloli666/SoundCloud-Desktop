import { type KeyboardEvent, memo } from 'react';
import { useSlice } from '../core';
import { useLang, useT } from '../i18n';
import { PublicMark, StaffMark } from './ConversationAvatar';
import { formatRowTime } from './format';

export const PublicRow = memo(function PublicRow({
  publicId,
  selected,
  onOpen,
}: {
  publicId: string | null;
  selected: boolean;
  onOpen: (convId: string) => void;
}) {
  const t = useT();
  const lang = useLang();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const conv = useSlice(publicId ? `chat_conv:${publicId}` : 'chat_conv:', (c) =>
    publicId ? c : undefined,
  );
  const rowTime = useSlice(publicId ? `ui_chat_time:${publicId}` : 'ui_chat_time:', (tm) =>
    publicId ? tm : undefined,
  );
  if (!publicId || !conv) return null;

  const fresh = conv.mention;
  const preview = !conv.last
    ? t('chPubTagline')
    : conv.last.kind === 'image'
      ? t('chPrevImage')
      : conv.last.snippet;

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      onOpen(conv.id);
    }
  };

  return (
    <div
      role="button"
      tabIndex={0}
      data-ui="chat-row"
      data-kind="public"
      aria-current={selected ? 'true' : undefined}
      aria-label={t('chPubTitle')}
      onClick={() => onOpen(conv.id)}
      onKeyDown={onKeyDown}
      className="ch-row ch-row--pinned"
    >
      <PublicMark size={44} live={selected} />
      <div className="ch-row__body">
        <div className="ch-row__top">
          <span className={fresh ? 'ch-row__title ch-row__title--fresh' : 'ch-row__title'}>
            {t('chPubTitle')}
          </span>
          <StaffMark role={conv.role} size={12} />
          {rowTime && <span className="ch-row__time">{formatRowTime(rowTime, lang)}</span>}
        </div>
        <div className="ch-row__bot">
          <span
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: 6,
              flexShrink: 0,
              color: 'rgb(var(--ink) / 0.6)',
              fontVariantNumeric: 'tabular-nums',
            }}
          >
            <span
              aria-hidden="true"
              style={{
                width: 6,
                height: 6,
                borderRadius: 999,
                background: 'rgb(var(--ok))',
              }}
            />
            {t('chPubOnline', { count: conv.members })}
          </span>
          <span className="ch-row__trunc" style={{ flex: 1 }}>
            {preview}
          </span>
          {fresh && (
            <span
              title={t('chPubPinged')}
              className={perf === 'beauty' ? 'ch-pill ch-pill--glow' : 'ch-pill'}
            >
              @
            </span>
          )}
        </div>
      </div>
    </div>
  );
});
