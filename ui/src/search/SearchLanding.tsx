import { memo, useMemo } from 'react';
import { rpc, useSlice } from '../core';
import type { SearchGenreChip } from '../core/gen/rpc';
import { useT } from '../i18n';
import { ClockIcon, CloseIcon, Empty, SparklesIcon } from '../ui';
import './SearchLanding.css';

const EMPTY_GENRES: ReadonlyArray<SearchGenreChip> = [];
const EMPTY_HISTORY: ReadonlyArray<string> = [];

function sameStrings(a: ReadonlyArray<string>, b: ReadonlyArray<string>): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i += 1) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

function sameGenres(a: ReadonlyArray<SearchGenreChip>, b: ReadonlyArray<SearchGenreChip>): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i += 1) {
    if (a[i]?.key !== b[i]?.key) return false;
  }
  return true;
}

export const SearchLanding = memo(function SearchLanding() {
  const t = useT();
  const genres = useSlice('ui.search_header', (s) => s?.genres ?? EMPTY_GENRES, sameGenres);
  const history = useSlice('ui.search_header', (s) => s?.history ?? EMPTY_HISTORY, sameStrings);

  const ribbon = useMemo(() => {
    if (genres.length === 0) return [];
    const reps = Math.max(2, Math.ceil(28 / genres.length));
    const wide: SearchGenreChip[] = [];
    for (let r = 0; r < reps; r += 1) {
      for (const g of genres) wide.push(g);
    }
    return [...wide, ...wide];
  }, [genres]);

  return (
    <div className="sr-landing">
      {ribbon.length > 0 && (
        <div className="sr-ticker">
          <div className="sr-ticker__track">
            {ribbon.map((g, i) => (
              <button
                key={`${g.key}-${i}`}
                type="button"
                data-ui="chip"
                className="sr-ticker__chip"
                onClick={() => void rpc('ui.search_pick_genre', { genre: g.key }).catch(() => {})}
              >
                <span
                  className="sr-ticker__dot"
                  style={{ background: g.color, boxShadow: `0 0 8px ${g.color}` }}
                />
                <span>{g.label}</span>
              </button>
            ))}
          </div>
        </div>
      )}

      {history.length > 0 ? (
        <section className="sr-hist">
          <div className="sr-hist__head">
            <span className="sr-hist__label">{t('searchHistory')}</span>
            <button
              type="button"
              className="sr-hist__clear"
              onClick={() => void rpc('library.search_clear').catch(() => {})}
            >
              {t('searchClearHistory')}
            </button>
          </div>
          <div className="sr-hist__list">
            {history.map((item) => (
              <span key={item} className="sr-hist__pill">
                <ClockIcon size={12} />
                <button
                  type="button"
                  className="sr-hist__query"
                  onClick={() =>
                    void rpc('ui.search_pick_history', { query: item }).catch(() => {})
                  }
                >
                  {item}
                </button>
                <button
                  type="button"
                  className="sr-hist__del"
                  aria-label={t('clear')}
                  onClick={() => void rpc('library.search_forget', { q: item }).catch(() => {})}
                >
                  <CloseIcon size={11} />
                </button>
              </span>
            ))}
          </div>
        </section>
      ) : (
        <div className="sr-landing__empty">
          <Empty
            icon={<SparklesIcon size={24} />}
            title={t('searchFirstTimeTitle')}
            hint={t('searchFirstTimeBody')}
          />
        </div>
      )}
    </div>
  );
});
