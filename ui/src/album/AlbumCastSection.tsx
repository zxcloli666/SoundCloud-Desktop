import { memo } from 'react';
import { useSlice } from '../core';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import { Avatar } from '../ui';
import './AlbumCastSection.css';

function roleLabelKey(role: string): MessageKey {
  switch (role.toLowerCase()) {
    case 'primary':
      return 'albPrimaryArtist';
    case 'featured':
      return 'albFeatured';
    case 'producer':
      return 'albProducer';
    case 'remixer':
      return 'albRemixer';
    default:
      return 'albFeatured';
  }
}

export const AlbumCastSection = memo(function AlbumCastSection() {
  const t = useT();
  const cast = useSlice('ui.album_cast', (s) => s);
  if (!cast || cast.total < 2) return null;

  return (
    <section className="alb-cast" data-ui="album-cast">
      <div className="alb-cast__head">
        <h2 className="alb-cast__title">{t('albCast')}</h2>
        <span className="alb-cast__count">{cast.total}</span>
      </div>
      <div className="alb-cast__groups">
        {cast.groups.map((group) => (
          <div key={group.role} className="alb-cast__group">
            <span className="alb-cast__role">{t(roleLabelKey(group.role))}</span>
            <div className="alb-cast__cards">
              {group.items.map((artist) => (
                <button
                  key={`${group.role}:${artist.id}`}
                  type="button"
                  className="alb-cast__card"
                  onClick={() => navigate(`/artist/${encodeURIComponent(artist.id)}`)}
                >
                  <Avatar src={artist.avatar_raw} alt={artist.name} size={26} />
                  <span className="alb-cast__name">{artist.name}</span>
                </button>
              ))}
            </div>
          </div>
        ))}
      </div>
    </section>
  );
});
