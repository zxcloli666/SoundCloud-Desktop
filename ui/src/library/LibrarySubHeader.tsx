import { memo, type ReactNode, useCallback, useState } from 'react';
import { rpc, useSlice } from '../core';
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

const LibraryFilterInput = memo(function LibraryFilterInput() {
  const t = useT();
  const [value, setValue] = useState('');

  const onChange = useCallback((next: string) => {
    setValue(next);
    void rpc('ui.library_set_filter', { query: next }).catch(() => {});
  }, []);

  const onClear = useCallback(() => {
    setValue('');
    void rpc('ui.library_set_filter', { query: '' }).catch(() => {});
  }, []);

  return (
    <Input
      value={value}
      onChange={onChange}
      onClear={onClear}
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

  return (
    <div className="lib-sub">
      <div className="lib-sub__nav">
        <Link to="/library" className="lib-sub__back">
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
          <PinQuickButton section={section} />
          {actions}
          {filterable && <LibraryFilterInput key={section} />}
        </div>
      </div>
    </div>
  );
});
