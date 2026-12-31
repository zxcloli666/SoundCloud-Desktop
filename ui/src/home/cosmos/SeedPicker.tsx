import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { rpc } from '../../core';
import type { Track } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import {
  CloseIcon,
  imageProxyUrl,
  SafeImg,
  SearchIcon,
  Segmented,
  type SegmentedOption,
} from '../../ui';
import { MAX_WAVE_SEEDS, type WaveAnchor, type WaveSeedItem } from './types';

type SeedPickerProps = {
  anchor: WaveAnchor;
  seedTracks: ReadonlyArray<WaveSeedItem>;
  seedArtists: ReadonlyArray<WaveSeedItem>;
  onAnchorChange: (anchor: WaveAnchor) => void;
  onSeedsChange: (tracks: WaveSeedItem[], artists: WaveSeedItem[]) => void;
};

type PickHit = {
  kind: 'track' | 'artist';
  item: WaveSeedItem;
};

export const SeedPicker = memo(function SeedPicker({
  anchor,
  seedTracks,
  seedArtists,
  onAnchorChange,
  onSeedsChange,
}: SeedPickerProps) {
  const t = useT();
  const [query, setQuery] = useState('');
  const [loading, setLoading] = useState(false);
  const [hits, setHits] = useState<Track[]>([]);
  const [open, setOpen] = useState(false);
  const seqRef = useRef(0);

  const anchorOptions = useMemo<ReadonlyArray<SegmentedOption<WaveAnchor>>>(
    () => [
      { value: 'library', label: t('waveAnchorLibrary') },
      { value: 'recent', label: t('waveAnchorRecent') },
      { value: 'custom', label: t('waveAnchorCustom') },
    ],
    [t],
  );

  const totalSeeds = seedTracks.length + seedArtists.length;
  const atLimit = totalSeeds >= MAX_WAVE_SEEDS;

  useEffect(() => {
    if (anchor !== 'custom') return;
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
  }, [anchor, query]);

  const results = useMemo<PickHit[]>(() => {
    const artistIds = new Set(seedArtists.map((a) => a.id));
    const trackIds = new Set(seedTracks.map((tr) => tr.id));
    const artists: PickHit[] = [];
    const tracks: PickHit[] = [];

    for (const track of hits) {
      const primary = track.enrichment?.primary_artist;
      if (primary?.id && !artistIds.has(primary.id) && artists.length < 3) {
        artistIds.add(primary.id);
        artists.push({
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
      if (tid && !trackIds.has(tid) && tracks.length < 5) {
        trackIds.add(tid);
        tracks.push({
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
    return [...artists, ...tracks];
  }, [hits, seedArtists, seedTracks]);

  const addSeed = useCallback(
    (hit: PickHit) => {
      if (atLimit) return;
      if (hit.kind === 'artist') {
        onSeedsChange([...seedTracks], [...seedArtists, hit.item]);
      } else {
        onSeedsChange([...seedTracks, hit.item], [...seedArtists]);
      }
      setQuery('');
      setHits([]);
      setOpen(false);
    },
    [atLimit, onSeedsChange, seedArtists, seedTracks],
  );

  const removeSeed = useCallback(
    (kind: 'track' | 'artist', id: string) => {
      if (kind === 'artist') {
        onSeedsChange(
          [...seedTracks],
          seedArtists.filter((item) => item.id !== id),
        );
      } else {
        onSeedsChange(
          seedTracks.filter((item) => item.id !== id),
          [...seedArtists],
        );
      }
    },
    [onSeedsChange, seedArtists, seedTracks],
  );

  const showDropdown = open && query.trim().length >= 2 && !atLimit;

  return (
    <div className="wc-group">
      <div className="wc-group__head">
        <span className="wc-label">{t('waveAnchorLabel')}</span>
        {anchor === 'custom' && (
          <span className="wc-meta">
            {totalSeeds}/{MAX_WAVE_SEEDS}
          </span>
        )}
      </div>
      <Segmented
        options={anchorOptions}
        value={anchor}
        onChange={onAnchorChange}
        ariaLabel={t('waveAnchorLabel')}
        className="wc-seg"
      />

      {anchor === 'custom' && (
        <div className="wc-seeds">
          {totalSeeds > 0 && (
            <div className="wc-seed-pills">
              {seedArtists.map((item) => (
                <SeedPill
                  key={`a:${item.id}`}
                  item={item}
                  round
                  closeLabel={t('close')}
                  onRemove={() => removeSeed('artist', item.id)}
                />
              ))}
              {seedTracks.map((item) => (
                <SeedPill
                  key={`t:${item.id}`}
                  item={item}
                  closeLabel={t('close')}
                  onRemove={() => removeSeed('track', item.id)}
                />
              ))}
            </div>
          )}

          {!atLimit && (
            <div className="wc-seed-search">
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
                placeholder={t('waveSeedsPlaceholder')}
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
                          addSeed(hit);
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
      )}
    </div>
  );
});

function SeedPill({
  item,
  round = false,
  closeLabel,
  onRemove,
}: {
  item: WaveSeedItem;
  round?: boolean;
  closeLabel: string;
  onRemove: () => void;
}) {
  return (
    <span className="wc-seed-pill">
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
