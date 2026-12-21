import { memo, type ReactNode, useEffect, useLayoutEffect, useRef } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import {
  ChevronLeftIcon,
  ChevronRightIcon,
  markChipEdges,
  revealChip,
  useChipScroller,
} from '../ui';
import './chat-chips.css';

const PAGE_SHARE = 0.7;

const EdgeButton = memo(function EdgeButton({
  side,
  label,
  onClick,
}: {
  side: 'prev' | 'next';
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onClick={onClick}
      className={`ch-chips-${side}`}
    >
      {side === 'prev' ? <ChevronLeftIcon size={15} /> : <ChevronRightIcon size={15} />}
    </button>
  );
});

export const ChipScroller = memo(function ChipScroller({
  active,
  children,
}: {
  active: string;
  children: ReactNode;
}) {
  const t = useT();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const smooth = perf !== 'light';
  const rowRef = useRef<HTMLDivElement>(null);
  useChipScroller(rowRef);

  useLayoutEffect(() => {
    if (rowRef.current) markChipEdges(rowRef.current);
  });

  useEffect(() => {
    if (active) revealChip(rowRef.current, smooth);
  }, [active, smooth]);

  const page = (direction: number) => {
    const row = rowRef.current;
    if (!row) return;
    const left = direction * row.clientWidth * PAGE_SHARE;
    row.scrollBy({ left, behavior: smooth ? 'smooth' : 'instant' });
  };

  return (
    <div className="ch-chips-wrap">
      <div ref={rowRef} className="ch-chips">
        {children}
      </div>
      <EdgeButton side="prev" label={t('chFilterBack')} onClick={() => page(-1)} />
      <EdgeButton side="next" label={t('chFilterMore')} onClick={() => page(1)} />
    </div>
  );
});
