import { memo, type ReactNode, useCallback, useEffect, useRef, useState } from 'react';
import { rpc, useCapabilities, useSlice } from '../core';
import type { LibrarySection } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { Link, navigate } from '../router';
import { SyncStatusChip } from '../sync';
import { ChevronLeftIcon, formatCount, IconButton, Input, PinIcon, SearchIcon } from '../ui';
import './LibrarySubHeader.css';

const SECTIONS: ReadonlyArray<{ id: LibrarySection; label: MessageKey }> = [
  { id: 'likes', label: 'quickLikes' },
  { id: 'superlikes', label: 'quickSuperlikes' },
  { id: 'playlists', label: 'quickPlaylists' },
  { id: 'following', label: 'quickFollowing' },
  { id: 'history', label: 'quickHistory' },
  { id: 'stats', label: 'quickStats' },
  { id: 'dislikes', label: 'quickDislikes' },
];

const FILTER_DEBOUNCE_MS = 160;

const LibraryFilterInput = memo(function LibraryFilterInput() {
  const t = useT();
  const [value, setValue] = useState('');
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const flush = useCallback((query: string) => {
    if (timerRef.current !== null) {
      clearTimeout(timerRef.current);
      timerRef.current = null;
    }
    void rpc('ui.library_set_filter', { query }).catch(() => {});
  }, []);

  useEffect(() => {
    return () => {
      if (timerRef.current !== null) clearTimeout(timerRef.current);
    };
  }, []);

  const onChange = useCallback((next: string) => {
    setValue(next);
    if (timerRef.current !== null) {
      clearTimeout(timerRef.current);
      timerRef.current = null;
    }
    if (next === '') {
      void rpc('ui.library_set_filter', { query: '' }).catch(() => {});
      return;
    }
    timerRef.current = setTimeout(() => {
      timerRef.current = null;
      void rpc('ui.library_set_filter', { query: next }).catch(() => {});
    }, FILTER_DEBOUNCE_MS);
  }, []);

  const onClear = useCallback(() => {
    setValue('');
    flush('');
  }, [flush]);

  return (
    <Input
      value={value}
      onChange={onChange}
      onClear={onClear}
      onKeyDown={(e) => {
        if (e.key === 'Enter') flush(value);
      }}
      clearLabel={t('libClearFilter')}
      placeholder={t('libFilter')}
      aria-label={t('libFilter')}
      icon={<SearchIcon size={14} />}
      className="lib-sub__filter"
    />
  );
});

const PinQuickButton = memo(function PinQuickButton({ section }: { section: LibrarySection }) {
  const t = useT();
  const pinned = useSlice('ui.library_layout', (l) => l?.quick_pinned.includes(section) ?? false);
  const label = pinned ? t('libUnpinQuick') : t('libPinQuick');

  const toggle = useCallback(() => {
    void rpc('ui.library_toggle_quick_pin', { section }).catch(() => {});
  }, [section]);

  return (
    <IconButton
      size="sm"
      variant="subtle"
      active={pinned}
      aria-label={label}
      title={label}
      icon={<PinIcon size={14} />}
      onClick={toggle}
    />
  );
});

export const LibrarySubHeader = memo(function LibrarySubHeader({
  section,
  title,
  count,
  filterable,
  actions,
}: {
  section: LibrarySection;
  title: string;
  count?: number | null;
  filterable: boolean;
  actions?: ReactNode;
}) {
  const t = useT();
  const caps = useCapabilities();

  return (
    <div className="lib-sub">
      <div className="lib-sub__nav">
        <Link to="/library" className="lib-sub__back" data-ui="back">
          <ChevronLeftIcon size={15} />
          <span>{t('navLibrary')}</span>
        </Link>
        <div role="tablist" aria-label={t('navLibrary')} className="lib-sub__tabs">
          {SECTIONS.map((tab) => {
            const active = tab.id === section;
            return (
              <button
                key={tab.id}
                type="button"
                role="tab"
                data-ui="tab"
                aria-selected={active}
                onClick={() => !active && navigate(`/library/${tab.id}`)}
                className={active ? 'lib-sub__tab is-active' : 'lib-sub__tab'}
              >
                {t(tab.label)}
              </button>
            );
          })}
        </div>
      </div>

      <div className="lib-sub__bar">
        <div className="lib-sub__titles">
          <h1 className="lib-sub__title">{title}</h1>
          {count != null && count > 0 && (
            <span className="lib-sub__count">{formatCount(count)}</span>
          )}
          <SyncStatusChip quietWhenSynced />
        </div>
        <div className="lib-sub__controls">
          {caps.desktop_layout && <PinQuickButton section={section} />}
          {actions}
          {filterable && <LibraryFilterInput key={section} />}
        </div>
      </div>
    </div>
  );
});
