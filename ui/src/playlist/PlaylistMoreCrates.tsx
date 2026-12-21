import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { openPlaylistMenu } from '../menu';
import { navigate } from '../router';
import { Card, imageProxyUrl, Shelf } from '../ui';
import './PlaylistMoreCrates.css';

export const PlaylistMoreCrates = memo(function PlaylistMoreCrates() {
  const t = useT();
  const more = useSlice('ui.playlist_more', (s) => s);
  if (!more || more.playlists.length === 0) return null;

  return (
    <section className="pl-more" data-ui="playlist-more">
      <div className="pl-more__head">
        <h2 className="pl-more__title">{t('plMoreCrates', { name: more.curator_name })}</h2>
      </div>
      <Shelf prevLabel={t('prev')} nextLabel={t('next')}>
        {more.playlists.map((item) => (
          <Card
            key={item.urn}
            dataUi="playlist-card"
            size="md"
            width={168}
            cover={imageProxyUrl(item.cover_raw, 't500x500')}
            title={item.title}
            subtitle={t('plTracksCount', { count: item.track_count ?? 0 })}
            onOpen={() => void rpc('ui.playlist_play_related', { urn: item.urn }).catch(() => {})}
            onTitleClick={() => navigate(`/playlist/${encodeURIComponent(item.urn)}`)}
            onContextMenu={(e) => openPlaylistMenu(e, item.urn)}
          />
        ))}
      </Shelf>
    </section>
  );
});
