import { memo, type ReactNode, useState } from 'react';
import { useT } from '../../i18n';
import { GripIcon } from '../../ui';

export type LayoutListItem = {
  id: string;
  icon: ReactNode;
  label: ReactNode;
  hint?: string;
  dimmed?: boolean;
  fixed?: boolean;
  trailing?: ReactNode;
};

export const RowIconButton = memo(function RowIconButton({
  label,
  active,
  onClick,
  children,
}: {
  label: string;
  active?: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      aria-pressed={active}
      onClick={onClick}
      className={active ? 'ap-list-btn is-active' : 'ap-list-btn'}
    >
      {children}
    </button>
  );
});

export const LayoutList = memo(function LayoutList({
  items,
  onMove,
}: {
  items: readonly LayoutListItem[];
  onMove: (from: string, to: string) => void;
}) {
  const t = useT();
  const [dragging, setDragging] = useState<string | null>(null);
  const [over, setOver] = useState<string | null>(null);

  const step = (id: string, delta: -1 | 1) => {
    const idx = items.findIndex((i) => i.id === id);
    const next = items[idx + delta];
    if (idx < 0 || !next || next.fixed) return;
    onMove(id, next.id);
  };

  return (
    <div className="ap-list">
      {items.map((item) => {
        const isDrag = dragging === item.id;
        const isOver = over === item.id && dragging !== null && dragging !== item.id && !item.fixed;
        const cls = isDrag
          ? 'ap-list-row is-dragging'
          : isOver
            ? 'ap-list-row is-over'
            : 'ap-list-row';
        return (
          <div
            key={item.id}
            data-layout-id={item.id}
            draggable={!item.fixed}
            className={cls}
            onDragStart={(e) => {
              if (item.fixed) {
                e.preventDefault();
                return;
              }
              e.dataTransfer.effectAllowed = 'move';
              e.dataTransfer.setData('text/plain', item.id);
              setDragging(item.id);
            }}
            onDragOver={(e) => {
              if (!dragging || dragging === item.id || item.fixed) return;
              e.preventDefault();
              e.dataTransfer.dropEffect = 'move';
              if (over !== item.id) setOver(item.id);
            }}
            onDragLeave={() => {
              if (over === item.id) setOver(null);
            }}
            onDrop={(e) => {
              e.preventDefault();
              const from = dragging ?? e.dataTransfer.getData('text/plain');
              setDragging(null);
              setOver(null);
              if (from && from !== item.id && !item.fixed) {
                onMove(from, item.id);
              }
            }}
            onDragEnd={() => {
              setDragging(null);
              setOver(null);
            }}
          >
            {item.fixed ? (
              <span className="ap-list-grip-gap" />
            ) : (
              <button
                type="button"
                className="ap-list-grip"
                aria-label={t('apLayoutDrag')}
                title={t('apLayoutDrag')}
                onKeyDown={(e) => {
                  if (e.key === 'ArrowUp') {
                    e.preventDefault();
                    step(item.id, -1);
                  } else if (e.key === 'ArrowDown') {
                    e.preventDefault();
                    step(item.id, 1);
                  }
                }}
              >
                <GripIcon size={14} />
              </button>
            )}
            <span className={item.dimmed ? 'ap-list-icon is-dim' : 'ap-list-icon'}>
              {item.icon}
            </span>
            <div className="ap-list-text">
              <div className={item.dimmed ? 'ap-list-title is-dim' : 'ap-list-title'}>
                {item.label}
              </div>
              {item.hint && <div className="ap-list-hint">{item.hint}</div>}
            </div>
            {item.trailing}
          </div>
        );
      })}
    </div>
  );
});
