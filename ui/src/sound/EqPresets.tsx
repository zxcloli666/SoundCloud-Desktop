import { memo, useEffect, useLayoutEffect, useRef } from 'react';
import { rpc, useSlice } from '../core';
import type { EqPresetItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Chip, CloseIcon, markChipEdges, revealChip, useChipScroller } from '../ui';

const EMPTY: EqPresetItem[] = [];

function apply(id: string) {
  void rpc('sound.apply_eq_preset', { id }).catch(() => {});
}

const OwnPreset = memo(function OwnPreset({ item, lit }: { item: EqPresetItem; lit: boolean }) {
  const t = useT();
  return (
    <span
      className={
        lit ? 'ui-chip snd-chip snd-chip--own is-active' : 'ui-chip snd-chip snd-chip--own'
      }
    >
      <button
        type="button"
        aria-pressed={lit}
        className="snd-chip__name"
        onClick={() => apply(item.id)}
      >
        {item.name}
      </button>
      <button
        type="button"
        title={t('sndEqDeletePreset')}
        aria-label={t('sndEqDeletePreset')}
        className="snd-chip__drop"
        onClick={() => void rpc('sound.delete_eq_preset', { id: item.id }).catch(() => {})}
      >
        <CloseIcon size={10} />
      </button>
    </span>
  );
});

export const EqPresets = memo(function EqPresets({
  full,
  onSave,
}: {
  full: boolean;
  onSave: () => void;
}) {
  const t = useT();
  const row = useRef<HTMLDivElement>(null);
  const on = useSlice('sound.eq', (s) => s?.enabled ?? false);
  const current = useSlice('sound.eq', (s) => s?.preset ?? 'flat');
  const items = useSlice('sound.presets', (s) => s?.items ?? EMPTY);
  useChipScroller(row);

  useLayoutEffect(() => {
    if (row.current) markChipEdges(row.current);
  });

  useEffect(() => {
    if (!full && current) revealChip(row.current, false);
  }, [current, full]);

  return (
    <div
      ref={row}
      data-ui="sound-eq-presets"
      data-full={full ? 'true' : undefined}
      className="sound-presets"
    >
      {items.map((item) => {
        const lit = on && current === item.id;
        if (full && item.own) return <OwnPreset key={item.id} item={item} lit={lit} />;
        return (
          <Chip
            key={item.id}
            className="snd-chip"
            active={lit}
            aria-pressed={lit}
            label={item.name}
            onClick={() => apply(item.id)}
          />
        );
      })}
      {current === 'custom' && (
        <Chip
          className="snd-chip"
          active={on}
          aria-pressed={on}
          disabled={!full}
          label={t('sndEqCustom')}
          onClick={onSave}
        />
      )}
    </div>
  );
});
