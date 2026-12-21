import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { SearchLayout, SearchMode } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  CloudIcon,
  DatabaseIcon,
  imageProxyUrl,
  LayoutGridIcon,
  ListIcon,
  MomentsIcon,
  SafeImg,
  SparklesIcon,
} from '../ui';
import './SearchModeTabs.css';

const EMPTY_COVERS: ReadonlyArray<string | null> = [];

function sameCovers(a: ReadonlyArray<string | null>, b: ReadonlyArray<string | null>): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i += 1) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

export const SearchModeTabs = memo(function SearchModeTabs() {
  const t = useT();
  const mode = useSlice('ui.search_header', (s) => s?.mode ?? 'catalog');
  const view = useSlice('ui.search_header', (s) => s?.view ?? 'covers');
  const layout = useSlice('ui.search_header', (s) => s?.layout ?? 'tiles');
  const searching = useSlice('ui.search_header', (s) => s?.searching ?? false);
  const covers = useSlice('ui.search_header', (s) => s?.preview_covers ?? EMPTY_COVERS, sameCovers);
  const compact = searching && view === 'moments';

  const modes: { id: SearchMode; label: string; hint: string; icon: React.ReactNode }[] = [
    {
      id: 'catalog',
      label: t('searchModeCatalog'),
      hint: t('searchModeCatalogHint'),
      icon: <DatabaseIcon size={13} />,
    },
    {
      id: 'vibe',
      label: t('searchModeVibe'),
      hint: t('searchModeVibeHint'),
      icon: <SparklesIcon size={13} />,
    },
    {
      id: 'soundcloud',
      label: t('searchModeSoundcloud'),
      hint: t('searchModeSoundcloudHint'),
      icon: <CloudIcon size={13} />,
    },
  ];

  const layouts: { id: SearchLayout; label: string; icon: React.ReactNode }[] = [
    { id: 'tiles', label: t('searchLayoutTiles'), icon: <LayoutGridIcon size={14} /> },
    { id: 'list', label: t('searchLayoutList'), icon: <ListIcon size={14} /> },
  ];

  const isCovers = view === 'covers';
  const viewLabel = isCovers ? t('searchViewMoments') : t('searchViewCovers');

  return (
    <div data-ui="search-strip" className={compact ? 'sr-strip sr-strip--compact' : 'sr-strip'}>
      <div role="tablist" data-ui="search-tabs" className="sr-pill-group">
        {modes.map((m) => (
          <button
            key={m.id}
            type="button"
            role="tab"
            data-ui="tab"
            aria-selected={mode === m.id}
            title={m.hint}
            className="sr-pill-seg"
            onClick={() => void rpc('library.search_prefs', { mode: m.id }).catch(() => {})}
          >
            {m.icon}
            <span>{m.label}</span>
          </button>
        ))}
      </div>

      {searching && (
        <button
          type="button"
          data-ui="search-view"
          title={`${viewLabel} (M)`}
          className="sr-view-btn"
          onClick={() =>
            void rpc('library.search_prefs', { view: isCovers ? 'moments' : 'covers' }).catch(
              () => {},
            )
          }
        >
          {isCovers && covers.length > 0 ? (
            <span className="sr-view-btn__stack" aria-hidden="true">
              {covers.slice(0, 3).map((raw, i) => {
                const src = imageProxyUrl(raw, 't67x67');
                const tilt = (i - 1) * 8;
                return (
                  <span
                    key={`${raw ?? 'none'}-${i}`}
                    className="sr-view-btn__chip"
                    style={{ transform: `rotate(${tilt}deg)` }}
                  >
                    <SafeImg src={src} alt="" draggable={false} fallback={<span />} />
                  </span>
                );
              })}
            </span>
          ) : isCovers ? (
            <MomentsIcon size={14} />
          ) : (
            <LayoutGridIcon size={14} />
          )}
          <span>{viewLabel}</span>
        </button>
      )}

      {searching && !compact && (
        <div
          data-ui="search-layout"
          role="radiogroup"
          aria-label={t('searchLayoutTiles')}
          className="sr-pill-group"
        >
          {layouts.map((opt) => (
            <button
              key={opt.id}
              type="button"
              role="radio"
              aria-checked={layout === opt.id}
              aria-label={opt.label}
              title={opt.label}
              className="sr-pill-seg sr-pill-seg--icon"
              onClick={() => void rpc('library.search_prefs', { layout: opt.id }).catch(() => {})}
            >
              {opt.icon}
            </button>
          ))}
        </div>
      )}
    </div>
  );
});
