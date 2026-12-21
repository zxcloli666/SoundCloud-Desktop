import { memo, useEffect, useRef } from 'react';
import type { ChatViewerItem } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { LoaderIcon } from '../../ui';
import { hideOnError } from './mediaUtils';

export const LightboxStrip = memo(function LightboxStrip({
  items,
  index,
  loadingOlder,
  onSelect,
}: {
  items: readonly ChatViewerItem[];
  index: number;
  loadingOlder: boolean;
  onSelect: (index: number) => void;
}) {
  const t = useT();
  const activeRef = useRef<HTMLButtonElement | null>(null);

  useEffect(() => {
    if (index < 0) return;
    activeRef.current?.scrollIntoView({ behavior: 'smooth', block: 'nearest', inline: 'center' });
  }, [index]);

  if (items.length <= 1) return null;

  return (
    <div className="ch-lb__strip">
      {loadingOlder && (
        <span className="ch-lb__strip-spin" aria-label={t('chGalViewLoading')}>
          <LoaderIcon size={14} className="ch-spin" />
        </span>
      )}
      {items.map((item, i) => {
        const active = i === index;
        return (
          <button
            key={`${item.client_id}:${item.media_id}:${i}`}
            ref={active ? activeRef : undefined}
            type="button"
            aria-current={active ? 'true' : undefined}
            aria-label={t('chGalTileOpen', { n: i + 1, total: items.length })}
            onClick={() => onSelect(i)}
            className={active ? 'ch-lb__thumb is-active' : 'ch-lb__thumb'}
          >
            <img
              key={item.thumb}
              src={item.thumb}
              alt=""
              draggable={false}
              decoding="async"
              loading="lazy"
              onError={hideOnError}
            />
          </button>
        );
      })}
    </div>
  );
});
