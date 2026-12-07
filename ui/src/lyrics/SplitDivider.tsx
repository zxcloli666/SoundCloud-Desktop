import { memo, type RefObject, useEffect, useRef, useState } from 'react';
import { startVisibleRaf } from '../core';
import { useT } from '../i18n';
import './SplitDivider.css';

const SPLIT_MIN = 0.32;
const SPLIT_MAX = 0.68;
const SPLIT_DEFAULT = 0.5;
const SPLIT_STEP = 0.03;

function clampSplit(ratio: number): number {
  return Math.max(SPLIT_MIN, Math.min(SPLIT_MAX, ratio));
}

export const SplitDivider = memo(function SplitDivider({
  splitRatio,
  onChange,
  layoutRef,
}: {
  splitRatio: number;
  onChange: (ratio: number) => void;
  layoutRef: RefObject<HTMLDivElement | null>;
}) {
  const t = useT();
  const [active, setActive] = useState(false);
  const dividerRef = useRef<HTMLDivElement | null>(null);
  const draggingRef = useRef(false);
  const dirtyRef = useRef(false);
  const pointerXRef = useRef(0);
  const grabOffsetRef = useRef(0);
  const dragRatioRef = useRef<number | null>(null);
  const splitPercent = splitRatio * 100;

  useEffect(() => {
    if (!active) return;
    const prevCursor = document.body.style.cursor;
    const prevSelect = document.body.style.userSelect;
    document.body.style.cursor = 'col-resize';
    document.body.style.userSelect = 'none';
    const apply = () => {
      if (!dirtyRef.current) return;
      dirtyRef.current = false;
      const layout = layoutRef.current;
      const divider = dividerRef.current;
      if (!layout || !divider) return;
      const rect = layout.getBoundingClientRect();
      if (rect.width <= 0) return;
      const ratio = clampSplit(
        (pointerXRef.current - grabOffsetRef.current - rect.left) / rect.width,
      );
      const percent = ratio * 100;
      layout.style.gridTemplateColumns = `${percent}% ${100 - percent}%`;
      divider.style.left = `${percent}%`;
      dragRatioRef.current = ratio;
    };
    const stopRaf = startVisibleRaf(apply);
    return () => {
      stopRaf();
      document.body.style.cursor = prevCursor;
      document.body.style.userSelect = prevSelect;
    };
  }, [active, layoutRef]);

  const stopDrag = () => {
    if (!draggingRef.current) return;
    draggingRef.current = false;
    if (dirtyRef.current) {
      dirtyRef.current = false;
      const layout = layoutRef.current;
      const divider = dividerRef.current;
      if (layout && divider) {
        const rect = layout.getBoundingClientRect();
        if (rect.width > 0) {
          const ratio = clampSplit(
            (pointerXRef.current - grabOffsetRef.current - rect.left) / rect.width,
          );
          const percent = ratio * 100;
          layout.style.gridTemplateColumns = `${percent}% ${100 - percent}%`;
          divider.style.left = `${percent}%`;
          dragRatioRef.current = ratio;
        }
      }
    }
    setActive(false);
    const ratio = dragRatioRef.current;
    dragRatioRef.current = null;
    if (ratio !== null) onChange(ratio);
  };

  return (
    <div
      ref={dividerRef}
      role="separator"
      data-ui="lyrics-split"
      aria-label={t('lyResizeLayout')}
      aria-orientation="vertical"
      aria-valuemin={Math.round(SPLIT_MIN * 100)}
      aria-valuemax={Math.round(SPLIT_MAX * 100)}
      aria-valuenow={Math.round(splitPercent)}
      tabIndex={0}
      className={active ? 'ly-split is-active' : 'ly-split'}
      style={{ left: `${splitPercent}%` }}
      onPointerDown={(event) => {
        event.preventDefault();
        const rect = event.currentTarget.getBoundingClientRect();
        grabOffsetRef.current = event.clientX - (rect.left + rect.width / 2);
        pointerXRef.current = event.clientX;
        draggingRef.current = true;
        setActive(true);
        event.currentTarget.setPointerCapture(event.pointerId);
      }}
      onDoubleClick={(event) => {
        event.preventDefault();
        onChange(SPLIT_DEFAULT);
      }}
      onPointerMove={(event) => {
        if (!draggingRef.current) return;
        pointerXRef.current = event.clientX;
        dirtyRef.current = true;
      }}
      onPointerUp={stopDrag}
      onPointerCancel={stopDrag}
      onLostPointerCapture={stopDrag}
      onKeyDown={(event) => {
        if (event.key === 'ArrowLeft') {
          event.preventDefault();
          onChange(clampSplit(splitRatio - SPLIT_STEP));
        } else if (event.key === 'ArrowRight') {
          event.preventDefault();
          onChange(clampSplit(splitRatio + SPLIT_STEP));
        }
      }}
    >
      <div className="ly-split__chrome">
        <div className="ly-split__line" />
        <div className="ly-split__pill">
          <span />
          <span />
          <span />
        </div>
      </div>
    </div>
  );
});
