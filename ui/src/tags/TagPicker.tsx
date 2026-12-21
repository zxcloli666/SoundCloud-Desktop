import { memo, useEffect, useState } from 'react';
import { rpc } from '../core';
import type { UnlockedTagView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CustomTagPill } from './UserTagBadge';
import './tags.css';

export const TagPicker = memo(function TagPicker({
  refreshKey = 0,
  showEmptyHint = false,
  onPick,
}: {
  refreshKey?: number;
  showEmptyHint?: boolean;
  onPick?: (tag: UnlockedTagView | null) => void;
}) {
  const t = useT();
  const [unlocked, setUnlocked] = useState<UnlockedTagView[]>([]);
  const [activeId, setActiveId] = useState<string | null>(null);
  const [loaded, setLoaded] = useState(false);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let alive = true;
    void refreshKey;
    void rpc('ui.tags_my_list')
      .then((res) => {
        if (!alive) return;
        setUnlocked(res.unlocked);
        setActiveId(res.active_tag_id);
        onPick?.(res.unlocked.find((item) => item.id === res.active_tag_id) ?? null);
        setLoaded(true);
      })
      .catch(() => {
        if (alive) setLoaded(true);
      });
    return () => {
      alive = false;
    };
  }, [refreshKey, onPick]);

  if (!loaded) return null;
  if (unlocked.length === 0) {
    if (!showEmptyHint) return null;
    return <div className="sc-tag-picker__empty">{t('shopPickerEmpty')}</div>;
  }

  const pick = (tagId: string | null) => {
    if (busy || tagId === activeId) return;
    setBusy(true);
    void rpc('ui.tags_set_active', { tag_id: tagId })
      .then((updated) => {
        const nextId = updated?.active_tag_id ?? null;
        setActiveId(nextId);
        onPick?.(unlocked.find((item) => item.id === nextId) ?? null);
      })
      .catch(() => {})
      .finally(() => setBusy(false));
  };

  return (
    <div className="sc-tag-picker" data-ui="tag-picker">
      <div className="sc-tag-picker__list">
        <button
          type="button"
          className="sc-tag-picker__btn"
          data-active={activeId === null}
          disabled={busy}
          onClick={() => pick(null)}
        >
          {t('shopNoTag')}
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
