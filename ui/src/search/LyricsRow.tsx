import { memo } from 'react';
import { rpc } from '../core';
import type { SearchTrackItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { QuoteIcon, Shelf } from '../ui';
import { CoverTile } from './CoverTile';
import './LyricsRow.css';

export const LyricsRow = memo(function LyricsRow({
  hits,
  hasMore,
  fetchingMore,
}: {
  hits: ReadonlyArray<SearchTrackItem>;
  hasMore: boolean;
  fetchingMore: boolean;
}) {
  const t = useT();
  if (hits.length === 0) return null;

  return (
    <section className="sr-lyrics">
      <h3 className="sr-lyrics__head">
        <QuoteIcon size={12} />
        <span>{t('searchInLyrics')}</span>
      </h3>
      <Shelf
        gap={12}
        prevLabel={t('homeScrollPrev')}
        nextLabel={t('homeScrollNext')}
        className="sr-lyrics__shelf sr-wall"
      >
        {hits.map((item) => (
          <div key={item.urn} className="sr-lyrics__cell">
            <CoverTile item={item} source="lyrics" />
          </div>
        ))}
        {hasMore && (
          <button
            type="button"
            disabled={fetchingMore}
            className="sr-lyrics__more"
            onClick={() => void rpc('ui.search_more', { scope: 'lyrics' }).catch(() => {})}
          >
            {fetchingMore && <span className="sr-lyrics__spin" />}
            <span>{t('searchShowMore')}</span>
          </button>
        )}
      </Shelf>
    </section>
  );
});
