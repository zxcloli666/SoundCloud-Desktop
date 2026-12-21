import { memo } from 'react';
import type { TagRarity } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { RARITY_ORDER_LIST } from './catalogLogic';
import { rarityLabelKey } from './format';

export const RarityFilterPills = memo(function RarityFilterPills({
  selected,
  counts,
  onToggle,
}: {
  selected: ReadonlyArray<TagRarity>;
  counts: Record<TagRarity, number>;
  onToggle: (rarity: TagRarity) => void;
}) {
  const t = useT();
  return (
    <div className="ts-rarity-group" data-ui="tag-shop-rarity-filters">
      {RARITY_ORDER_LIST.map((rarity) => {
        const active = selected.includes(rarity);
        const count = counts[rarity];
        return (
          <button
            key={rarity}
            type="button"
            aria-pressed={active}
            className={[
              'ts-rarity-pill',
              `ts-rarity-pill--${rarity}`,
              active && 'is-active',
              count === 0 && !active && 'is-empty',
            ]
              .filter(Boolean)
              .join(' ')}
            onClick={() => onToggle(rarity)}
          >
            <span className="ts-rarity-pill__dot" />
            <span>{t(rarityLabelKey(rarity))}</span>
            <span className="ts-rarity-pill__num">{count}</span>
          </button>
        );
      })}
    </div>
  );
});
