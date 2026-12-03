import { memo, useEffect, useRef } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { LinkOpen } from './LinkOpen';
import { SearchLanding } from './SearchLanding';
import { SearchModeTabs } from './SearchModeTabs';
import { SearchMoments } from './SearchMoments';
import { SearchResults } from './SearchResults';
import './SearchPage.css';

function isTyping(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    (target instanceof HTMLElement && target.isContentEditable)
  );
}

export const SearchPage = memo(function SearchPage() {
  const searching = useSlice('ui.search_header', (s) => s?.searching ?? false);
  const view = useSlice('ui.search_header', (s) => s?.view ?? 'covers');
  const query = useSlice('ui.search_header', (s) => s?.query ?? '');
  const hasLink = useSlice('ui.search_header', (s) => s?.link != null);
  const moments = searching && view === 'moments';
  const prevQuery = useRef(query);

  useEffect(() => {
    void rpc('ui.search_mount', { mounted: true }).catch(() => {});
    return () => {
      void rpc('ui.search_mount', { mounted: false }).catch(() => {});
    };
  }, []);

  useEffect(() => {
    if (prevQuery.current === query) return;
    prevQuery.current = query;
    const scroller = document.querySelector<HTMLElement>('[data-ui="main"]');
    scroller?.scrollTo({ top: 0, behavior: 'auto' });
  }, [query]);

  useEffect(() => {
    if (!searching) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.code !== 'KeyM' || e.repeat || e.metaKey || e.ctrlKey || e.altKey) return;
      if (isTyping(e.target)) return;
      e.preventDefault();
      e.stopPropagation();
      const nextView = view === 'covers' ? 'moments' : 'covers';
      void rpc('library.search_prefs', { view: nextView }).catch(() => {});
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [searching, view]);

  return (
    <section
      data-ui="page"
      data-page="search"
      className={moments ? 'sr-page sr-page--moments' : 'sr-page'}
    >
      <ProfileScope id="search-page">
        {hasLink ? (
          <LinkOpen />
        ) : (
          <>
            <ProfileScope id="search-strip">
              <SearchModeTabs />
            </ProfileScope>
            <ProfileScope id="search-results">
              {!searching ? <SearchLanding /> : moments ? <SearchMoments /> : <SearchResults />}
            </ProfileScope>
          </>
        )}
      </ProfileScope>
    </section>
  );
});
