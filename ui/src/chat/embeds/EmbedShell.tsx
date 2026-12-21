import { memo, type ReactNode, useState } from 'react';
import { usePageVisible, useSlice } from '../../core';
import type { EmbedKind } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CloseIcon, imageProxyUrl, MusicNoteIcon } from '../../ui';
import { formatMsClock } from '../threadFormat';

export const EmbedShell = memo(function EmbedShell({
  kind,
  compact = false,
  playing = false,
  closed = false,
  onRemove,
  children,
}: {
  kind: EmbedKind;
  compact?: boolean;
  playing?: boolean;
  closed?: boolean;
  onRemove?: () => void;
  children: ReactNode;
}) {
  const t = useT();
  const cls = [
    'ch-emb',
    `ch-emb--${kind}`,
    compact && 'is-compact',
    playing && 'is-playing',
    closed && 'is-closed',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <div data-ui="chat-embed" data-kind={kind} className={cls}>
      {children}
      {onRemove && (
        <button
          type="button"
          title={t('chEmbRemove')}
          aria-label={t('chEmbRemove')}
          onClick={onRemove}
          className="ch-emb__remove"
        >
          <CloseIcon size={12} />
        </button>
      )}
    </div>
  );
});

export const EmbedSleeve = memo(function EmbedSleeve({
  artworkUrl,
  playing = false,
  action,
}: {
  artworkUrl: string | null;
  playing?: boolean;
  action?: ReactNode;
}) {
  const visible = usePageVisible();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const src = imageProxyUrl(artworkUrl, 't200x200');
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  const spin = playing && visible && perf !== 'light';

  return (
    <div className={playing ? 'ch-emb__sleeve is-playing' : 'ch-emb__sleeve'}>
      <span aria-hidden="true" className={spin ? 'ch-emb__vinyl is-spinning' : 'ch-emb__vinyl'} />
      <div className="ch-emb__art">
        {src && brokenSrc !== src ? (
          <img src={src} alt="" decoding="async" onError={() => setBrokenSrc(src)} />
        ) : (
          <MusicNoteIcon size={20} />
        )}
        {action}
      </div>
    </div>
  );
});

export const TimestampChip = memo(function TimestampChip({
  atMs,
  onClick,
}: {
  atMs: number;
  onClick: () => void;
}) {
  const t = useT();
  const time = formatMsClock(atMs);
  return (
    <button
      type="button"
      title={t('chEmbTrackFrom', { time })}
      onClick={onClick}
      className="ch-emb__ts"
    >
      {time}
    </button>
  );
});
