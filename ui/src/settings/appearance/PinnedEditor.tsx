import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { Avatar, CloseIcon, imageProxyUrl, ListMusicIcon, SafeImg } from '../../ui';
import { LayoutList, RowIconButton } from './LayoutList';

function moveId(list: readonly string[], from: string, to: string): string[] {
  const fromIdx = list.indexOf(from);
  const toIdx = list.indexOf(to);
  if (fromIdx < 0 || toIdx < 0 || fromIdx === toIdx) return [...list];
  const next = [...list];
  const [item] = next.splice(fromIdx, 1);
  if (item !== undefined) next.splice(toIdx, 0, item);
  return next;
}

export const PinnedEditor = memo(function PinnedEditor() {
  const t = useT();
  const playlists = useSlice('ui.layouts', (l) => l?.pinned_playlists ?? []);
  const artists = useSlice('ui.layouts', (l) => l?.pinned_artists ?? []);

  const playlistUrns = playlists.map((p) => p.urn);
  const artistIds = artists.map((a) => a.id);

  return (
    <>
      <div data-ui="settings-row" className="set-row ap-stack" style={{ padding: '12px 0' }}>
        <div className="ap-subhead">{t('apLayoutPinned')}</div>
        {playlists.length === 0 ? (
          <p className="set-muted">{t('apLayoutPinnedEmpty')}</p>
        ) : (
          <LayoutList
            onMove={(from, to) =>
              void rpc('settings.desktop_reorder_pinned_playlists', {
                urns: moveId(playlistUrns, from, to),
              }).catch(() => {})
            }
            items={playlists.map((pl) => {
              const cover = imageProxyUrl(pl.artwork_url, 't200x200');
              return {
                id: pl.urn,
                icon: (
                  <SafeImg
                    src={cover}
                    alt=""
                    decoding="async"
                    fallback={<ListMusicIcon size={15} />}
                  />
                ),
                label: pl.title,
                trailing: (
                  <RowIconButton
                    label={t('apLayoutUnpin')}
                    onClick={() =>
                      void rpc('settings.desktop_unpin_playlist', { urn: pl.urn }).catch(() => {})
                    }
                  >
                    <CloseIcon size={13} />
                  </RowIconButton>
                ),
              };
            })}
          />
        )}
      </div>

      <div data-ui="settings-row" className="set-row ap-stack" style={{ padding: '12px 0' }}>
        <div className="ap-subhead">{t('apLayoutPinnedArtists')}</div>
        {artists.length === 0 ? (
          <p className="set-muted">{t('apLayoutPinnedArtistsEmpty')}</p>
        ) : (
          <LayoutList
            onMove={(from, to) =>
              void rpc('settings.desktop_reorder_pinned_artists', {
                ids: moveId(artistIds, from, to),
              }).catch(() => {})
            }
            items={artists.map((artist) => ({
              id: artist.id,
              icon: <Avatar src={artist.avatar_url} alt={artist.name} size={28} />,
              label: artist.name,
              trailing: (
                <RowIconButton
                  label={t('apLayoutUnpin')}
                  onClick={() =>
                    void rpc('settings.desktop_unpin_artist', { id: artist.id }).catch(() => {})
                  }
                >
                  <CloseIcon size={13} />
                </RowIconButton>
              ),
            }))}
          />
        )}
      </div>
    </>
  );
});
