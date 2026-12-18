import { memo, useEffect, useState } from 'react';
import { rpc } from '../core';
import type { UnlockedTagView } from '../core/gen/rpc';
import { CustomTagPill } from './UserTagBadge';
import './tags.css';

export const TagPicker = memo(function TagPicker() {
  const [unlocked, setUnlocked] = useState<UnlockedTagView[]>([]);
  const [activeId, setActiveId] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let alive = true;
    void rpc('ui.tags_my_list')
      .then((res) => {
        if (!alive) return;
        setUnlocked(res.unlocked);
        setActiveId(res.activeTagId);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, []);

  if (unlocked.length === 0) return null;

  const pick = (tagId: string | null) => {
    if (busy || tagId === activeId) return;
    setBusy(true);
    void rpc('ui.tags_set_active', { tagId })
      .then((updated) => {
        setActiveId(updated?.activeTagId ?? null);
      })
      .catch(() => {})
      .finally(() => setBusy(false));
  };

  return (
    <div className="sc-tag-picker">
      <div className="sc-tag-picker__list">
        <button
          type="button"
          className="sc-tag-picker__btn"
          data-active={activeId === null}
          disabled={busy}
          onClick={() => pick(null)}
        >
          Без тега
        </button>
        {unlocked.map((tag) => (
          <button
            key={tag.id}
            type="button"
            className="sc-tag-picker__btn"
            data-active={activeId === tag.id}
            disabled={busy}
            onClick={() => pick(tag.id)}
          >
            <CustomTagPill label={tag.label} gradient={tag.gradient} style={tag.style} />
          </button>
        ))}
      </div>
    </div>
  );
});
