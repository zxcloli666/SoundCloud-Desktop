import { memo, type ReactNode, useCallback } from 'react';

export const VirtualRow = memo(function VirtualRow({
  rowKey,
  index,
  offset,
  bindNode,
  renderRow,
}: {
  rowKey: string;
  index: number;
  offset: number;
  bindNode: (key: string, node: HTMLDivElement | null) => void;
  renderRow: (key: string, index: number) => ReactNode;
}) {
  const refCb = useCallback(
    (node: HTMLDivElement | null) => {
      bindNode(rowKey, node);
    },
    [rowKey, bindNode],
  );
  return (
    <div
      data-row-key={rowKey}
      ref={refCb}
      className="ch-tl__item"
      style={{ transform: `translateY(${offset}px)` }}
    >
      {renderRow(rowKey, index)}
    </div>
  );
});
