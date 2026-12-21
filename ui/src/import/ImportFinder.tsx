import { memo, useEffect, useRef, useState } from 'react';
import { rpc } from '../core';
import type { ImportRow, Track } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { CloseIcon, imageProxyUrl, SafeImg, SearchIcon, Skeleton, TrashIcon } from '../ui';
import './ImportFinder.css';

export const TrackCover = memo(function TrackCover({
  artworkUrl,
}: {
  artworkUrl: string | null | undefined;
}) {
  const src = artworkUrl ? imageProxyUrl(artworkUrl, 't120x120') : null;
  return (
    <span className="imp-cover">
      <SafeImg src={src} alt="" loading="lazy" className="imp-cover__img" />
    </span>
  );
});

export const ImportFinder = memo(function ImportFinder({
  row,
  onPick,
  onRemove,
  onClose,
}: {
  row: ImportRow;
  onPick: (track: Track) => void;
  onRemove: () => void;
  onClose: () => void;
}) {
  const t = useT();
  const inputRef = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState(() => row.finder_query);
  const [loading, setLoading] = useState(false);
  const [results, setResults] = useState<Track[]>([]);
  const [searched, setSearched] = useState(false);
  const seqRef = useRef(0);

  useEffect(() => {
    inputRef.current?.focus();
    inputRef.current?.select();
  }, []);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return;
      e.preventDefault();
      e.stopImmediatePropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  useEffect(() => {
    const trimmed = query.trim();
    const seq = ++seqRef.current;
    if (trimmed.length < 2) {
      setResults([]);
      setLoading(false);
      setSearched(false);
      return;
    }
    setLoading(true);
    void rpc('import.find_tracks', { query: trimmed }).then(
      (tracks) => {
        if (seqRef.current !== seq) return;
        setResults(tracks);
        setLoading(false);
        setSearched(true);
      },
      () => {
        if (seqRef.current !== seq) return;
        setResults([]);
        setLoading(false);
        setSearched(true);
      },
    );
  }, [query]);

  return (
    <ProfileScope id="import-finder">
      <div role="dialog" aria-label={t('impFind')} className="imp-finder">
        <div className="imp-finder__sub">
          <span className="imp-finder__title">{row.title}</span>
          {row.artist && ` · ${row.artist}`}
        </div>
        <div className="imp-finder__bar">
          <div className="imp-finder__field">
            <SearchIcon size={14} />
            <input
              ref={inputRef}
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder={t('impFindPlaceholder')}
              className="imp-finder__input"
            />
          </div>
          {row.urn && (
            <button
              type="button"
              onClick={onRemove}
              aria-label={t('impRemoveMatch')}
              title={t('impRemoveMatch')}
              className="imp-finder__rm"
            >
              <TrashIcon size={14} />
            </button>
          )}
          <button
            type="button"
            onClick={onClose}
            aria-label={t('close')}
            className="imp-finder__close"
          >
            <CloseIcon size={12} />
          </button>
        </div>

        <ul className="imp-finder__list">
          {loading &&
            Array.from({ length: 4 }, (_, i) => (
              <li key={i} className="imp-finder__skel">
                <Skeleton width={36} height={36} radius={8} />
                <div className="imp-finder__skel-txt">
                  <Skeleton width="66%" height={12} radius={6} />
                  <Skeleton width="36%" height={10} radius={6} />
                </div>
              </li>
            ))}
          {!loading &&
            results.map((track) => (
              <li key={track.urn}>
                <button
                  type="button"
                  onClick={() => onPick(track)}
                  className={
                    row.urn === track.urn ? 'imp-finder__hit is-picked' : 'imp-finder__hit'
                  }
                >
                  <TrackCover artworkUrl={track.artwork_url ?? track.user.avatar_url} />
                  <span className="imp-finder__hit-meta">
                    <span className="imp-finder__hit-title">{track.title}</span>
                    <span className="imp-finder__hit-artist">{track.user.username}</span>
                  </span>
                </button>
              </li>
            ))}
          {!loading && searched && results.length === 0 && (
            <li className="imp-finder__empty">{t('impFindEmpty')}</li>
          )}
        </ul>
      </div>
    </ProfileScope>
  );
});
