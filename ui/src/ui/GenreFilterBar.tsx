import { memo, useCallback, useMemo, useRef, useState } from 'react';
import type { GenreCountItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CheckIcon, CloseIcon, SearchIcon } from './Icons';
import { Menu } from './Menu';
import './GenreFilterBar.css';

const TOP_VISIBLE = 10;

export const GenreFilterBar = memo(function GenreFilterBar({
  selected,
  available,
  onChange,
}: {
  selected: ReadonlyArray<string>;
  available: ReadonlyArray<GenreCountItem>;
  onChange: (next: string[]) => void;
}) {
  const t = useT();
  const [searchOpen, setSearchOpen] = useState(false);
  const [searchQuery, setSearchQuery] = useState('');
  const moreRef = useRef<HTMLButtonElement | null>(null);

  const selectedSet = useMemo(() => new Set(selected.map((g) => g.toLowerCase())), [selected]);

  const toggle = useCallback(
    (name: string) => {
      const lower = name.toLowerCase();
      if (selectedSet.has(lower)) {
        onChange(selected.filter((g) => g.toLowerCase() !== lower));
      } else {
        onChange([...selected, name]);
      }
    },
    [onChange, selected, selectedSet],
  );

  const visible = useMemo(() => {
    const top = available.slice(0, TOP_VISIBLE);
    const seen = new Set(top.map((item) => item.name.toLowerCase()));
    const extras: GenreCountItem[] = [];
    for (const s of selected) {
      if (!seen.has(s.toLowerCase())) {
        const found = available.find((a) => a.name.toLowerCase() === s.toLowerCase());
        extras.push(found ?? { name: s, count: 0 });
      }
    }
    return [...extras, ...top];
  }, [available, selected]);

  const filteredAll = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    if (!q) return available;
    return available.filter((g) => g.name.toLowerCase().includes(q));
  }, [available, searchQuery]);

  if (available.length === 0 && selected.length === 0) return null;

  return (
    <div className="ui-gbar" data-ui="genre-filter-bar">
      {selected.length > 0 && (
        <button
          type="button"
          className="ui-gbar__clear"
          onClick={() => onChange([])}
          title={t('clear')}
        >
          <CloseIcon size={10} />
          <span>{t('genreClear')}</span>
        </button>
      )}
      <div className="ui-gbar__chips">
        {visible.map((g) => {
          const active = selectedSet.has(g.name.toLowerCase());
          return (
            <button
              key={g.name}
              type="button"
              data-active={active ? 'true' : undefined}
              className={active ? 'ui-gbar__chip is-active' : 'ui-gbar__chip'}
              onClick={() => toggle(g.name)}
            >
              <span>{g.name}</span>
              {g.count > 0 && <span className="ui-gbar__num">{g.count}</span>}
            </button>
          );
        })}
        {available.length > TOP_VISIBLE && (
          <button
            ref={moreRef}
            type="button"
            className="ui-gbar__more"
            onClick={() => setSearchOpen((v) => !v)}
          >
            <SearchIcon size={11} />
            <span>{t('genreMore', { count: available.length })}</span>
          </button>
        )}
      </div>

      <Menu
        open={searchOpen}
        anchorRef={moreRef}
        align="end"
        width={256}
        ariaLabel={t('homeGenres')}
        onClose={() => {
          setSearchOpen(false);
          setSearchQuery('');
        }}
        className="ui-gbar-pop"
      >
        <div className="ui-gbar-pop__search">
          <SearchIcon size={12} />
          <input
            type="text"
            value={searchQuery}
            placeholder={t('genreSearchPlaceholder')}
            className="ui-gbar-pop__input"
            onChange={(e) => setSearchQuery(e.target.value)}
          />
        </div>
        <div className="ui-gbar-pop__list">
          {filteredAll.map((g) => {
            const active = selectedSet.has(g.name.toLowerCase());
            return (
              <button
                key={g.name}
                type="button"
                className={active ? 'ui-gbar-pop__item is-active' : 'ui-gbar-pop__item'}
                onClick={() => toggle(g.name)}
              >
                <span className="ui-gbar-pop__name">{g.name}</span>
                <span className="ui-gbar-pop__count">{g.count}</span>
                {active && <CheckIcon size={12} />}
              </button>
            );
          })}
        </div>
      </Menu>
    </div>
  );
});
