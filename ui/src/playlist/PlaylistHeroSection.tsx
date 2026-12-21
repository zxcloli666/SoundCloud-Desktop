import { memo, useCallback, useMemo, useRef } from 'react';
import { rpc, useSlice } from '../core';
import { type MessageKey, useLang, useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import { navigate } from '../router';
import {
  Avatar,
  CalendarIcon,
  ClockIcon,
  EntityHero,
  formatCount,
  formatDateShort,
  formatDurationLong,
  imageProxyUrl,
  LibraryIcon,
  RefreshIcon,
} from '../ui';
import { CrateStack } from './CrateStack';
import { PlaylistActionsBar } from './PlaylistActionsBar';
import './PlaylistCurator.css';
import './PlaylistHeroSection.css';

function kindMessage(key: string): MessageKey {
  switch (key) {
    case 'collection':
      return 'plKindCollection';
    case 'album':
      return 'plKindAlbum';
    case 'ep':
      return 'plKindEp';
    case 'single':
      return 'plKindSingle';
    default:
      return 'plKindSet';
  }
}

const CuratorCard = memo(function CuratorCard() {
  const t = useT();
  const curator = useSlice('ui.playlist_curator', (c) => c);
  if (!curator?.urn) return null;

  const goUser = () => navigate(`/user/${encodeURIComponent(curator.urn)}`);
  const avatar = imageProxyUrl(curator.avatar_raw, 't200x200');

  return (
    <div className="pl-curator">
      <div className="pl-curator__head">
        <button type="button" onClick={goUser} className="pl-curator__av">
          <Avatar src={avatar} alt={curator.username} size={48} />
        </button>
        <div className="pl-curator__id">
          <span className="pl-curator__kicker">{t('plCuratedBy')}</span>
          <button type="button" onClick={goUser} className="pl-curator__name">
            <StyledNick userId={curator.urn} name={curator.username} compact />
          </button>
        </div>
        {!curator.is_owner && (
          <button
            type="button"
            onClick={() => void rpc('ui.playlist_toggle_follow').catch(() => {})}
            className={curator.followed ? 'pl-follow is-on' : 'pl-follow'}
          >
            {curator.followed ? t('userFollowing') : t('userFollow')}
          </button>
        )}
      </div>

      {(curator.followers != null || curator.track_count != null) && (
        <div className="pl-curator__orbs">
          {curator.followers != null && (
            <div className="pl-stat-orb">
              <span className="pl-stat-orb__val">{formatCount(curator.followers)}</span>
              <span className="pl-stat-orb__lbl">{t('userFollowers')}</span>
            </div>
          )}
          {curator.track_count != null && (
            <div className="pl-stat-orb">
              <span className="pl-stat-orb__val">{formatCount(curator.track_count)}</span>
              <span className="pl-stat-orb__lbl">{t('userTracks')}</span>
            </div>
          )}
        </div>
      )}

      {curator.description && (
        <div className="pl-curator__note">
          <span className="pl-curator__note-lbl">{t('plLinerNote')}</span>
          <p className="pl-curator__note-txt">{curator.description}</p>
        </div>
      )}
    </div>
  );
});

export const PlaylistHeroSection = memo(function PlaylistHeroSection({
  onEdit,
  onDupes,
  onDelete,
  onShare,
}: {
  onEdit: () => void;
  onDupes: () => void;
  onDelete: () => void;
  onShare: () => void;
}) {
  const t = useT();
  const lang = useLang();
  const hero = useSlice('ui.playlist_hero', (h) => h);
  const coverInput = useRef<HTMLInputElement | null>(null);
  const onChangeCover = useCallback(() => coverInput.current?.click(), []);

  const glow = useMemo(() => hero?.genres.map((g) => g.color) ?? [], [hero?.genres]);

  if (!hero?.loaded) return null;

  return (
    <EntityHero
      bodyDataUi="playlist-hero"
      glow={glow}
      media={
        <CrateStack
          urn={hero.urn}
          title={hero.title}
          covers={hero.covers}
          trackCount={hero.track_count}
          isOwner={hero.is_owner}
          coverChange={hero.cover_change}
          inputRef={coverInput}
        />
      }
      badges={
        <>
          <span className="ui-hero__chip ui-hero__chip--strong">
            <LibraryIcon size={11} />
            {t(kindMessage(hero.kind_key))}
          </span>
          {hero.genres.length > 1 && (
            <span className="ui-hero__chip">
              {t('plSpansGenres', { count: hero.genres.length })}
            </span>
          )}
        </>
      }
      title={<h1>{hero.title}</h1>}
      subtitle={
        hero.genres.length > 0 ? (
          <div className="pl-genres">
            {hero.genres.map((g) => (
              <span key={g.genre} className="pl-genres__item">
                <span className="pl-genres__dot" style={{ background: g.color }} />
                {g.genre}
              </span>
            ))}
          </div>
        ) : undefined
      }
      meta={
        <>
          {hero.duration_ms > 0 && (
            <span className="ui-hero__chip">
              <ClockIcon size={11} />
              {formatDurationLong(hero.duration_ms)}
            </span>
          )}
          {hero.last_modified && (
            <span className="ui-hero__chip">
              <CalendarIcon size={11} />
              {t('plLastEdited', { date: formatDateShort(hero.last_modified, lang) })}
            </span>
          )}
          {hero.label_name && <span className="ui-hero__chip">{hero.label_name}</span>}
          {hero.delivery === 'sending' && (
            <span className="ui-hero__chip">
              <span className="ui-save-spin" aria-hidden="true" />
              {t('plSendingSc')}
            </span>
          )}
          {hero.delivery === 'blocked' && (
            <span className="ui-hero__chip">
              <RefreshIcon size={11} />
              {t('plNotSentSc')}
            </span>
          )}
        </>
      }
      actions={
        <PlaylistActionsBar
          hero={hero}
          onEdit={onEdit}
          onChangeCover={onChangeCover}
          onDupes={onDupes}
          onDelete={onDelete}
          onShare={onShare}
        />
      }
      extra={<CuratorCard />}
    />
  );
});
