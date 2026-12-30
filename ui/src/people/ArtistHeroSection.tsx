import { memo, useCallback, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import {
  BanIcon,
  CheckIcon,
  ChevronDownIcon,
  EntityHero,
  GlobeIcon,
  MicVocalIcon,
  PauseIcon,
  PinIcon,
  PlayIcon,
  RichText,
  SocialIcon,
  UserPlusIcon,
} from '../ui';
import { AvatarArtifact, StatOrb, starTitleStyle, VerifiedBadge } from './PeopleHeroParts';

const ArtistPlayAllButton = memo(function ArtistPlayAllButton() {
  const t = useT();
  const playing = useSlice('ui.artist_play', (p) => p?.playing_all ?? false);
  const canPlay = useSlice('ui.artist_play', (p) => p?.can_play_all ?? false);

  return (
    <button
      type="button"
      disabled={!canPlay}
      onClick={() => void rpc('ui.artist_play_all').catch(() => {})}
      className="pp-act-primary"
    >
      <span className="pp-act-primary__ic">
        {playing ? <PauseIcon size={13} /> : <PlayIcon size={13} />}
      </span>
      <span>{playing ? t('pause') : t('plPlayAll')}</span>
    </button>
  );
});

export const ArtistHeroSection = memo(function ArtistHeroSection() {
  const t = useT();
  const hero = useSlice('ui.artist_hero', (h) => h);
  const [bioOpenFor, setBioOpenFor] = useState<string | null>(null);
  const heroId = hero?.id ?? null;
  const bioOpen = heroId !== null && bioOpenFor === heroId;

  const toggleBio = useCallback(() => {
    setBioOpenFor((prev) => (prev === heroId ? null : heroId));
  }, [heroId]);

  if (!hero?.loaded) return null;

  return (
    <EntityHero
      bodyDataUi="artist-hero"
      glow={hero.glow}
      star={hero.has_star}
      media={
        <AvatarArtifact
          name={hero.name}
          avatarRaw={hero.avatar_raw}
          hasStar={hero.has_star}
          aura={hero.aura}
        />
      }
      badges={
        <>
          {hero.verified && (
            <VerifiedBadge
              title={t('trVerifiedArtist', { confidence: hero.confidence.toFixed(2) })}
            />
          )}
          {hero.country && (
            <span className="ui-hero__chip">
              <GlobeIcon size={11} />
              <span>{hero.country}</span>
            </span>
          )}
          <span className="ui-hero__chip ui-hero__chip--strong">
            <MicVocalIcon size={11} />
            <span>{t('artTitle')}</span>
          </span>
        </>
      }
      title={<h1 style={hero.has_star ? starTitleStyle(hero.aura) : undefined}>{hero.name}</h1>}
      subtitle={
        hero.bio ? (
          <button type="button" onClick={toggleBio} className="pp-bio-toggle">
            <p className={bioOpen ? 'pp-bio-text' : 'pp-bio-text is-clamped'}>
              <RichText parts={hero.bio_parts} fallback={hero.bio} />
            </p>
            <span className="pp-bio-more">
              <span className={bioOpen ? 'pp-bio-more__chev is-open' : 'pp-bio-more__chev'}>
                <ChevronDownIcon size={12} />
              </span>
              <span>{bioOpen ? t('trShowLess') : t('trShowMore')}</span>
            </span>
          </button>
        ) : undefined
      }
      meta={
        hero.sc_accounts.length > 0 || hero.socials.length > 0 ? (
          <div className="pp-social-row">
            {hero.sc_accounts.map((acc) => {
              const roleLabel =
                acc.role === 'main'
                  ? t('artMainAccount')
                  : acc.role === 'demo'
                    ? t('artDemoAccount')
                    : acc.role;
              return (
                <button
                  key={acc.sc_user_id}
                  type="button"
                  onClick={() => navigate(`/user/${encodeURIComponent(acc.urn)}`)}
                  className="pp-chip-link"
                >
                  <SocialIcon kind="soundcloud" size={13} />
                  <span className="pp-chip-link__label">{roleLabel}</span>
                  {acc.verified && (
                    <span className="pp-chip-link__ok">
                      <CheckIcon size={11} />
                    </span>
                  )}
                </button>
              );
            })}
            {hero.socials.map((s) => (
              <button
                key={s.url}
                type="button"
                onClick={() => void rpc('opener.open_url', { url: s.url }).catch(() => {})}
                className="pp-chip-link"
              >
                <SocialIcon kind={s.kind} size={13} />
                <span className="pp-chip-link__label">{s.label}</span>
              </button>
            ))}
          </div>
        ) : undefined
      }
      actions={
        <>
          <ArtistPlayAllButton />
          {hero.primary_sc_user_urn && (
            <button
              type="button"
              data-ui="artist-follow"
              aria-pressed={hero.is_followed}
              onClick={() => void rpc('ui.artist_toggle_follow').catch(() => {})}
              className={hero.is_followed ? 'pp-act-pill is-pinned' : 'pp-act-pill'}
            >
              {hero.is_followed ? <CheckIcon size={14} /> : <UserPlusIcon size={14} />}
              <span>{hero.is_followed ? t('usrFollowing') : t('usrFollow')}</span>
            </button>
          )}
          <button
            type="button"
            aria-pressed={hero.is_pinned}
            onClick={() => void rpc('ui.artist_toggle_pin').catch(() => {})}
            className={hero.is_pinned ? 'pp-act-pill is-pinned' : 'pp-act-pill'}
          >
            <PinIcon size={14} />
            <span>{hero.is_pinned ? t('artPinned') : t('artPin')}</span>
          </button>
          <button
            type="button"
            aria-pressed={hero.is_blocked}
            title={hero.is_blocked ? t('artUnblock') : t('artBlockHint')}
            onClick={() => void rpc('ui.artist_toggle_block').catch(() => {})}
            className={hero.is_blocked ? 'pp-act-pill is-danger' : 'pp-act-pill'}
          >
            <BanIcon size={14} />
            <span>{hero.is_blocked ? t('artBlocked') : t('artBlock')}</span>
          </button>
        </>
      }
      aside={
        <div className="pp-stats-col">
          <StatOrb value={hero.track_count_primary} label={t('artStatsTracks')} />
          <StatOrb value={hero.track_count_featured} label={t('artStatsFeatured')} />
          <StatOrb value={hero.album_count} label={t('artStatsAlbums')} />
          <StatOrb value={hero.related_count} label={t('artStatsRelated')} />
        </div>
      }
    />
  );
});
