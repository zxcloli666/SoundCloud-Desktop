import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { rpc } from '../../core';
import type { Track } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CloseIcon, imageProxyUrl, SafeImg, SearchIcon } from '../../ui';
import { MAX_WAVE_SEEDS, type WaveSeedItem } from './types';

type SeedSearchBoxProps = {
  tracks: ReadonlyArray<WaveSeedItem>;
  artists: ReadonlyArray<WaveSeedItem>;
  placeholder: string;
  mode?: 'seed' | 'avoid';
  onChange: (tracks: WaveSeedItem[], artists: WaveSeedItem[]) => void;
};

type PickHit = {
  kind: 'track' | 'artist';
  item: WaveSeedItem;
};

export const SeedSearchBox = memo(function SeedSearchBox({
  tracks,
  artists,
  placeholder,
  mode = 'seed',
  onChange,
}: SeedSearchBoxProps) {
  const t = useT();
  const [query, setQuery] = useState('');
  const [loading, setLoading] = useState(false);
  const [hits, setHits] = useState<Track[]>([]);
  const [open, setOpen] = useState(false);
  const seqRef = useRef(0);

  const total = tracks.length + artists.length;
  const atLimit = total >= MAX_WAVE_SEEDS;
  const avoid = mode === 'avoid';

  useEffect(() => {
    const trimmed = query.trim();
    const seq = ++seqRef.current;
    if (trimmed.length < 2) {
      setHits([]);
      setLoading(false);
      return;
    }
    setLoading(true);
    const timer = window.setTimeout(() => {
      void rpc('import.find_tracks', { query: trimmed }).then(
        (list) => {
          if (seqRef.current !== seq) return;
          setHits(Array.isArray(list) ? list.slice(0, 8) : []);
          setLoading(false);
        },
        () => {
          if (seqRef.current !== seq) return;
          setHits([]);
          setLoading(false);
        },
      );
    }, 240);
    return () => window.clearTimeout(timer);
  }, [query]);

  const results = useMemo<PickHit[]>(() => {
    const artistIds = new Set(artists.map((a) => a.id));
    const trackIds = new Set(tracks.map((tr) => tr.id));
    const foundArtists: PickHit[] = [];
    const foundTracks: PickHit[] = [];

    for (const track of hits) {
      const primary = track.enrichment?.primary_artist;
      if (primary?.id && !artistIds.has(primary.id) && foundArtists.length < 3) {
        artistIds.add(primary.id);
        foundArtists.push({
          kind: 'artist',
          item: {
            id: primary.id,
            title: primary.name || track.user.username,
            artist: '',
            artwork_url: primary.avatar_url ?? track.user.avatar_url ?? null,
          },
        });
      }
      const tid = String(track.id);
      if (tid && !trackIds.has(tid) && foundTracks.length < 5) {
        trackIds.add(tid);
        foundTracks.push({
          kind: 'track',
          item: {
            id: tid,
            title: track.title,
            artist: track.user.username,
            artwork_url: track.artwork_url ?? track.user.avatar_url ?? null,
          },
        });
      }
    }
    return [...foundArtists, ...foundTracks];
  }, [artists, hits, tracks]);

  const addItem = useCallback(
    (hit: PickHit) => {
      if (atLimit) return;
      if (hit.kind === 'artist') {
        onChange([...tracks], [...artists, hit.item]);
      } else {
        onChange([...tracks, hit.item], [...artists]);
      }
      setQuery('');
      setHits([]);
      setOpen(false);
    },
    [artists, atLimit, onChange, tracks],
  );

  const removeItem = useCallback(
    (kind: 'track' | 'artist', id: string) => {
      if (kind === 'artist') {
        onChange(
          [...tracks],
          artists.filter((item) => item.id !== id),
        );
      } else {
        onChange(
          tracks.filter((item) => item.id !== id),
          [...artists],
        );
      }
    },
    [artists, onChange, tracks],
  );

  const showDropdown = open && query.trim().length >= 2 && !atLimit;

  return (
    <div className="wc-seeds">
      {total > 0 && (
        <div className="wc-seed-pills">
          {artists.map((item) => (
            <SeedPill
              key={`a:${item.id}`}
              item={item}
              round
              avoid={avoid}
              closeLabel={t('close')}
              onRemove={() => removeItem('artist', item.id)}
            />
          ))}
          {tracks.map((item) => (
            <SeedPill
              key={`t:${item.id}`}
              item={item}
              avoid={avoid}
              closeLabel={t('close')}
              onRemove={() => removeItem('track', item.id)}
            />
          ))}
        </div>
      )}

      {!atLimit && (
        <div className={avoid ? 'wc-seed-search wc-seed-search--avoid' : 'wc-seed-search'}>
          <SearchIcon size={13} />
          <input
            type="text"
            value={query}
            onFocus={() => setOpen(true)}
            onBlur={() => window.setTimeout(() => setOpen(false), 160)}
            onChange={(e) => {
              setQuery(e.target.value);
              setOpen(true);
            }}
            placeholder={placeholder}
            className="wc-seed-input"
          />
          {showDropdown && (
            <div className="wc-seed-drop" role="listbox">
              {loading && <div className="wc-seed-drop__empty">...</div>}
              {!loading && results.length === 0 && (
                <div className="wc-seed-drop__empty">{t('waveSeedsEmpty')}</div>
              )}
              {!loading &&
                results.map((hit) => (
                  <button
                    key={`${hit.kind}:${hit.item.id}`}
                    type="button"
                    className="wc-seed-hit"
                    onMouseDown={(e) => {
                      e.preventDefault();
                      addItem(hit);
                    }}
                  >
                    <span
                      className={
                        hit.kind === 'artist' ? 'wc-seed-hit__art is-round' : 'wc-seed-hit__art'
                      }
                    >
                      <SafeImg
                        src={imageProxyUrl(hit.item.artwork_url, 't200x200')}
                        alt=""
                        className="wc-seed-hit__img"
                      />
                    </span>
                    <span className="wc-seed-hit__body">
                      <span className="wc-seed-hit__title">{hit.item.title}</span>
                      {hit.item.artist && (
                        <span className="wc-seed-hit__sub">{hit.item.artist}</span>
                      )}
                    </span>
                    <span className="wc-seed-hit__kind">
                      {hit.kind === 'artist' ? t('waveSeedsArtist') : t('waveSeedsTrack')}
                    </span>
                  </button>
                ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
});

function SeedPill({
  item,
  round = false,
  avoid = false,
  closeLabel,
  onRemove,
}: {
  item: WaveSeedItem;
  round?: boolean;
  avoid?: boolean;
  closeLabel: string;
  onRemove: () => void;
}) {
  return (
    <span className={avoid ? 'wc-seed-pill wc-seed-pill--avoid' : 'wc-seed-pill'}>
      <span className={round ? 'wc-seed-pill__art is-round' : 'wc-seed-pill__art'}>
        <SafeImg
          src={imageProxyUrl(item.artwork_url, 't200x200')}
          alt=""
          className="wc-seed-pill__img"
        />
      </span>
      <span className="wc-seed-pill__name">{item.title}</span>
      <button type="button" className="wc-seed-pill__rm" aria-label={closeLabel} onClick={onRemove}>
        <CloseIcon size={10} />
      </button>
    </span>
  );
}
