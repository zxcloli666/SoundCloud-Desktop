import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { DiscoverTab } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CloseIcon, formatCount, SearchIcon, Skeleton } from '../ui';

const SEARCH_DEBOUNCE_MS = 220;

export type ChipOption<T extends string> = { id: T; label: string; count?: number };

export function FilterRow<T extends string>({
  options,
  active,
  onChange,
  wrap,
}: {
  options: ReadonlyArray<ChipOption<T>>;
  active: T;
  onChange: (next: T) => void;
  wrap?: boolean;
}) {
  return (
    <div className={wrap ? 'ds-filter-row is-wrap' : 'ds-filter-row'}>
      {options.map((opt) => (
        <button
          key={opt.id}
          type="button"
          data-ui="chip"
          data-active={active === opt.id ? 'true' : undefined}
          className={active === opt.id ? 'ds-filter-chip is-active' : 'ds-filter-chip'}
          onClick={() => onChange(opt.id)}
        >
          <span>{opt.label}</span>
          {opt.count !== undefined && (
            <span className="ds-filter-chip__count">{formatCount(opt.count)}</span>
          )}
        </button>
      ))}
    </div>
  );
}

export const CatalogControls = memo(function CatalogControls({
  tab,
  query,
}: {
  tab: DiscoverTab;
  query: string;
}) {
  const t = useT();
  const albumsCount = useSlice('ui.discover_atlas', (a) => a?.albums_count ?? null);
  const artistsCount = useSlice('ui.discover_atlas', (a) => a?.artists_count ?? null);
  const [draft, setDraft] = useState(query);
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    setDraft(query);
  }, [query]);

  useEffect(
    () => () => {
      if (timerRef.current !== null) clearTimeout(timerRef.current);
    },
    [],
  );

  const onInput = useCallback((value: string) => {
    setDraft(value);
    if (timerRef.current !== null) clearTimeout(timerRef.current);
    timerRef.current = setTimeout(() => {
      void rpc('ui.discover_set_query', { query: value }).catch(() => {});
    }, SEARCH_DEBOUNCE_MS);
  }, []);

  const onClear = useCallback(() => {
    if (timerRef.current !== null) clearTimeout(timerRef.current);
    setDraft('');
    void rpc('ui.discover_set_query', { query: '' }).catch(() => {});
  }, []);

  return (
    <div className="ds-cat-bar">
      <div className="ds-cat-tabs" role="tablist">
        <button
          type="button"
          data-ui="tab"
          role="tab"
          aria-selected={tab === 'albums'}
          className="ds-cat-tab"
          onClick={() => void rpc('ui.discover_set_tab', { tab: 'albums' }).catch(() => {})}
        >
          <span>{t('discTabAlbums')}</span>
          {albumsCount !== null && (
            <span className="ds-cat-tab__count">{formatCount(albumsCount)}</span>
          )}
        </button>
        <button
          type="button"
          data-ui="tab"
          role="tab"
          aria-selected={tab === 'artists'}
          className="ds-cat-tab"
          onClick={() => void rpc('ui.discover_set_tab', { tab: 'artists' }).catch(() => {})}
        >
          <span>{t('discTabArtists')}</span>
          {artistsCount !== null && (
            <span className="ds-cat-tab__count">{formatCount(artistsCount)}</span>
          )}
        </button>
      </div>

      <div className="ds-cat-search">
        <span className="ds-cat-search__ico">
          <SearchIcon size={14} />
        </span>
        <input
          type="text"
          value={draft}
          onChange={(e) => onInput(e.target.value)}
          placeholder={t('discSearchPlaceholder')}
          className="ds-cat-search__input"
        />
        {draft && (
          <button
            type="button"
            className="ds-cat-search__clear"
            aria-label={t('clear')}
            onClick={onClear}
          >
            <CloseIcon size={12} />
          </button>
        )}
      </div>
    </div>
  );
});

export const AlbumSkeleton = memo(function AlbumSkeleton({ count }: { count: number }) {
  return (
    <div className="ds-cat-skel-al">
      {Array.from({ length: count }, (_, i) => (
        <div key={i} className="ds-cat-skel-card">
          <Skeleton height={180} radius={16} />
          <Skeleton height={12} width="75%" radius={999} />
          <Skeleton height={10} width="50%" radius={999} />
        </div>
      ))}
    </div>
  );
});

export const ArtistSkeleton = memo(function ArtistSkeleton({ count }: { count: number }) {
  return (
    <div className="ds-cat-skel-ar">
      {Array.from({ length: count }, (_, i) => (
        <div key={i} className="ds-cat-skel-ar-card">
          <Skeleton width={92} height={92} radius={999} />
          <Skeleton height={12} width={96} radius={999} />
          <Skeleton height={10} width={64} radius={999} />
        </div>
      ))}
    </div>
  );
});
