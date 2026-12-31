import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { isPageVisible, rpc, startVisibleInterval } from '../core';
import type { UnlockedTagView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CustomTagPill } from './UserTagBadge';
import './tags.css';

const TAG_PICKER_REFRESH_MS = 90_000;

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
  const [failed, setFailed] = useState(false);
  const retryAfterPick = useRef(false);
  const aliveRef = useRef(true);
  const busyRef = useRef(false);
  const onPickRef = useRef(onPick);
  const lastLoadedAtRef = useRef(0);
  const requestIdRef = useRef(0);

  onPickRef.current = onPick;

  useEffect(() => {
    aliveRef.current = true;
    return () => {
      aliveRef.current = false;
      requestIdRef.current++;
    };
  }, []);

  const load = useCallback((force: boolean) => {
    if (busyRef.current) {
      retryAfterPick.current ||= force;
      return;
    }
    lastLoadedAtRef.current = Date.now();
    const reqId = ++requestIdRef.current;
    void rpc('ui.tags_my_list')
      .then((res) => {
        if (!aliveRef.current || reqId !== requestIdRef.current) return;
        setFailed(false);
        setUnlocked(res.unlocked);
        setActiveId(res.active_tag_id);
        onPickRef.current?.(res.unlocked.find((item) => item.id === res.active_tag_id) ?? null);
        setLoaded(true);
      })
      .catch(() => {
        if (aliveRef.current && reqId === requestIdRef.current) setFailed(true);
      });
  }, []);

  useEffect(() => {
    if (isPageVisible()) {
      load(true);
    }
    return startVisibleInterval(() => load(false), TAG_PICKER_REFRESH_MS, {
      onShow: () => {
        if (Date.now() - lastLoadedAtRef.current >= TAG_PICKER_REFRESH_MS) {
          load(false);
        }
      },
    });
  }, [load]);

  useEffect(() => {
    if (refreshKey > 0) {
      load(true);
    }
  }, [refreshKey, load]);

  const retry = failed && (
    <button type="button" className="sc-tag-picker__btn" onClick={() => load(true)}>
      {t('retry')}
    </button>
  );
  if (!loaded || (failed && !unlocked.length)) return retry || null;
  if (unlocked.length === 0) {
    if (!showEmptyHint) return null;
    return <div className="sc-tag-picker__empty">{t('shopPickerEmpty')}</div>;
  }

  const pick = (tagId: string | null) => {
    if (busyRef.current || tagId === activeId) return;
    busyRef.current = true;
    const request = ++requestIdRef.current;
    setFailed(false);
    setBusy(true);
    void rpc('ui.tags_set_active', { tag_id: tagId })
      .then((updated) => {
        if (!aliveRef.current || request !== requestIdRef.current) return;
        const nextId = updated?.active_tag_id ?? null;
        setActiveId(nextId);
        onPickRef.current?.(unlocked.find((item) => item.id === nextId) ?? null);
      })
      .catch(() => {
        if (aliveRef.current && request === requestIdRef.current) setFailed(true);
      })
      .finally(() => {
        if (!aliveRef.current || request !== requestIdRef.current) return;
        busyRef.current = false;
        setBusy(false);
        if (retryAfterPick.current) {
          retryAfterPick.current = false;
          load(true);
        }
      });
  };

  return (
    <div className="sc-tag-picker" data-ui="tag-picker">
      <div className="sc-tag-picker__list">
        <button
          type="button"
          className="sc-tag-picker__btn"
          aria-pressed={activeId === null}
          data-active={activeId === null}
          disabled={busy}
          onClick={() => pick(null)}
        >
          {t('shopNoTag')}
        </button>
        {retry}
        {unlocked.map((tag) => (
          <button
            key={tag.id}
            type="button"
            className="sc-tag-picker__btn"
            aria-pressed={activeId === tag.id}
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
