import { type CSSProperties, memo } from 'react';
import type { DiscoverAtlasNode } from '../core/gen/rpc';

export function DiceIcon() {
  return (
    <svg
      width={12}
      height={12}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={2}
      aria-hidden="true"
    >
      <rect x="3" y="3" width="18" height="18" rx="4" />
      <circle cx="9" cy="9" r="1.3" fill="currentColor" stroke="none" />
      <circle cx="15" cy="15" r="1.3" fill="currentColor" stroke="none" />
    </svg>
  );
}

export const AtlasOrb = memo(function AtlasOrb({
  node,
  active,
  onSelect,
  onKeyDown,
  setRef,
}: {
  node: DiscoverAtlasNode;
  active: boolean;
  onSelect: (genre: string) => void;
  onKeyDown: (e: React.KeyboardEvent) => void;
  setRef: (el: HTMLButtonElement | null) => void;
}) {
  const style = {
    '--x': `${node.x}%`,
    '--y': `${node.y}%`,
    '--sz': `${node.size_px}px`,
    '--col': node.color,
  } as CSSProperties;

  return (
    <button
      ref={setRef}
      type="button"
      data-ui="chip"
      role="radio"
      aria-checked={active}
      tabIndex={active ? 0 : -1}
      className="at-orb"
      style={style}
      onClick={() => onSelect(node.key)}
      onKeyDown={onKeyDown}
    >
      <span className="at-orb-core" aria-hidden="true" />
      <span className="at-orb-lbl">
        <span>{node.label}</span>
        {node.share_pct !== null && <span className="at-orb-share">{node.share_pct}%</span>}
      </span>
    </button>
  );
});
