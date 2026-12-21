import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { DestinationMode, ImportPlaylistOption } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { HeartIcon, ListMusicIcon, PlusIcon } from '../ui';
import { TrackCover } from './ImportFinder';
import './ImportDestination.css';

const EMPTY_OPTIONS: ImportPlaylistOption[] = [];

const MODES: ReadonlyArray<{ id: DestinationMode; label: MessageKey }> = [
  { id: 'create', label: 'impModeCreate' },
  { id: 'likes', label: 'impModeLikes' },
  { id: 'existing', label: 'impModeExisting' },
];

type DestSnap = {
  mode: DestinationMode;
  name: string;
  playlistUrn: string | null;
  firstMatchedUrn: string | null;
  foundCount: number;
};

const sameDest = (a: DestSnap, b: DestSnap) =>
  a.mode === b.mode &&
  a.name === b.name &&
  a.playlistUrn === b.playlistUrn &&
  a.firstMatchedUrn === b.firstMatchedUrn &&
  a.foundCount === b.foundCount;

const FirstCoverLeaf = memo(function FirstCoverLeaf({ urn }: { urn: string | null }) {
  const art = useSlice(`track:${urn ?? ''}`, (tr) =>
    urn ? (tr?.artwork_url ?? tr?.user.avatar_url ?? null) : null,
  );
  return <TrackCover artworkUrl={art} />;
});

export const ImportDestination = memo(function ImportDestination() {
  const t = useT();
  const snap = useSlice(
    'import.state',
    (s): DestSnap => ({
      mode: s?.destination.mode ?? 'create',
      name: s?.destination.name ?? '',
      playlistUrn: s?.destination.playlist_urn ?? null,
      firstMatchedUrn: s?.first_matched_urn ?? null,
      foundCount: s?.found_count ?? 0,
    }),
    sameDest,
  );
  const playlists = useSlice('ui.import_playlists', (p) => p?.items ?? EMPTY_OPTIONS);

  const patch = (next: { mode?: DestinationMode; name?: string; playlistUrn?: string | null }) => {
    void rpc('import.set_destination', next).catch(() => {});
  };

  return (
    <div className="imp-dest">
      <div role="radiogroup" aria-label={t('impDestination')} className="imp-seg imp-seg--full">
        {MODES.map(({ id, label }) => (
          <button
            key={id}
            type="button"
            role="radio"
            aria-checked={snap.mode === id}
            onClick={() => patch({ mode: id })}
            className={snap.mode === id ? 'imp-seg__opt is-on' : 'imp-seg__opt'}
          >
            {id === 'create' ? (
              <PlusIcon size={13} />
            ) : id === 'likes' ? (
              <HeartIcon size={13} />
            ) : (
              <ListMusicIcon size={13} />
            )}
            <span>{t(label)}</span>
          </button>
        ))}
      </div>

      {snap.mode === 'create' && (
        <div className="imp-dest__create">
          <FirstCoverLeaf urn={snap.firstMatchedUrn} />
          <input
            value={snap.name}
            onChange={(e) => patch({ name: e.target.value })}
            placeholder={t('impNamePlaceholder')}
            className="imp-input"
          />
          <span className="imp-mono imp-dest__count">{snap.foundCount}</span>
        </div>
      )}

      {snap.mode === 'existing' && (
        <select
          value={snap.playlistUrn ?? ''}
          onChange={(e) => patch({ playlistUrn: e.target.value || null })}
          className="imp-input imp-select"
        >
          <option value="">{t('impPickPlaylist')}</option>
          {playlists.map((pl) => (
            <option key={pl.urn} value={pl.urn}>
              {pl.title}
            </option>
          ))}
        </select>
      )}
    </div>
  );
});
