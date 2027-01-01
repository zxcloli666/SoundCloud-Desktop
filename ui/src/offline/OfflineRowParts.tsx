import {
  type ButtonHTMLAttributes,
  memo,
  type ReactNode,
  type PointerEvent as ReactPointerEvent,
  useCallback,
} from 'react';
import type { TrackMenuSurface } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { openTrackMenu } from '../menu';
import { type SelectionKey, useRowSelect } from '../selection';
import { GripIcon, MusicNoteIcon, SafeImg } from '../ui';

export const OfflineRowFrame = memo(function OfflineRowFrame({
  urn,
  index,
  sortable,
  dragging = false,
  selectionKey,
  menuSurface = 'offline',
  className,
  onPointerDownRow,
  children,
}: {
  urn: string;
  index: number;
  sortable: boolean;
  dragging?: boolean;
  selectionKey?: SelectionKey | null;
  menuSurface?: TrackMenuSurface;
  className?: string;
  onPointerDownRow?: (index: number, event: ReactPointerEvent<HTMLElement>) => void;
  children: ReactNode;
}) {
  const select = useRowSelect(selectionKey, urn);
  const onPointerDown = useCallback(
    (event: ReactPointerEvent<HTMLDivElement>) => {
      if (!sortable || !onPointerDownRow) return;
      onPointerDownRow(index, event);
    },
    [index, onPointerDownRow, sortable],
  );
  const cls = ['off-row', className].filter(Boolean).join(' ');

  return (
    <ProfileScope id="offline-track-row">
      <div
        data-ui="track-row"
        data-picked={select['data-picked']}
        data-dragging={dragging ? 'true' : undefined}
        onClickCapture={select.onClickCapture}
        onPointerDown={sortable ? onPointerDown : undefined}
        onContextMenu={(event) => openTrackMenu(event, { urn, surface: menuSurface, selectionKey })}
        className={cls}
      >
        {children}
      </div>
    </ProfileScope>
  );
});

export const OfflineRowIndex = memo(function OfflineRowIndex({
  index,
  sortable,
}: {
  index: number;
  sortable: boolean;
}) {
  return (
    <div className={sortable ? 'off-row__idx is-grab' : 'off-row__idx'}>
      <span className="off-row__num">{index + 1}</span>
      {sortable && (
        <span className="off-row__grip" aria-hidden="true">
          <GripIcon size={13} />
        </span>
      )}
    </div>
  );
});

export const OfflineRowArtwork = memo(function OfflineRowArtwork({
  src,
  label,
  onClick,
  disabled,
  fallback,
  overlay,
}: {
  src: string | null;
  label: string;
  onClick: () => void;
  disabled?: boolean;
  fallback?: ReactNode;
  overlay?: ReactNode;
}) {
  return (
    <button
      type="button"
      disabled={disabled}
      onClick={onClick}
      aria-label={label}
      className="off-row__art"
    >
      <SafeImg
        data-ui="artwork"
        src={src}
        alt=""
        loading="lazy"
        decoding="async"
        className="off-row__art-img"
        fallback={
          <span className="off-row__art-fallback">{fallback ?? <MusicNoteIcon size={15} />}</span>
        }
      />
      {overlay != null && <span className="off-row__art-ov">{overlay}</span>}
    </button>
  );
});

export const OfflineRowInfo = memo(function OfflineRowInfo({
  title,
  titleClassName,
  children,
}: {
  title: string;
  titleClassName?: string;
  children?: ReactNode;
}) {
  return (
    <div className="off-row__info">
      <p data-ui="track-title" className={titleClassName ?? 'off-row__title'}>
        {title}
      </p>
      {children}
    </div>
  );
});

export const OfflineRowActions = memo(function OfflineRowActions({
  children,
}: {
  children: ReactNode;
}) {
  return <div className="off-row__acts">{children}</div>;
});

export const OfflineActionButton = memo(function OfflineActionButton({
  tone,
  className,
  children,
  ...rest
}: Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'type' | 'className'> & {
  tone?: 'play' | 'bad';
  className?: string;
  children: ReactNode;
}) {
  const cls = [
    'off-act',
    tone === 'play' && 'off-act--play',
    tone === 'bad' && 'off-act--bad',
    className,
  ]
    .filter(Boolean)
    .join(' ');
  return (
    <button type="button" className={cls} {...rest}>
      {children}
    </button>
  );
});
