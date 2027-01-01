import { memo, useCallback, useLayoutEffect, useState } from 'react';
import { useOpenChat } from '../chat/openChat';
import { ShareButton } from '../chat/share/ShareButton';
import { rpc, useSlice } from '../core';
import { latestRequest } from '../core/latestRequest';
import { ProfileScope } from '../core/profile';
import { useLang, useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import { navigate } from '../router';
import { ProfileEditModal } from '../settings/account/ProfileEditModal';
import { openStar } from '../star';
import { StudioMarkIcon, useArtistStudio } from '../studio';
import { UserTagBadge } from '../tags/UserTagBadge';
import {
  BanIcon,
  CalendarIcon,
  ChevronDownIcon,
  EntityHero,
  formatDateShort,
  GlobeIcon,
  MessageCircleIcon,
  OpenExternalIcon,
  PaletteIcon,
  PauseIcon,
  PinIcon,
  PlayIcon,
  RichText,
  SocialIcon,
  SparklesIcon,
} from '../ui';
import { UploadTrackButton } from '../upload';
import { AuraPicker } from './AuraPicker';
import {
  AvatarArtifact,
  CopyLinkButton,
  ProChip,
  StatOrb,
  starTitleStyle,
  VerifiedBadge,
} from './PeopleHeroParts';
import { ProfileBanner } from './ProfileBanner';

const UserFollowButton = memo(function UserFollowButton() {
  const t = useT();
  const following = useSlice('ui.user_follow', (f) => f?.following ?? false);
  const busy = useSlice('ui.user_follow', (f) => f?.busy ?? false);

  return (
    <ProfileScope id="user-follow-btn">
      <button
        type="button"
        disabled={busy}
        aria-pressed={following}
        onClick={() => void rpc('ui.user_toggle_follow').catch(() => {})}
        className={following ? 'pp-act-pill' : 'pp-act-pill is-follow'}
      >
        <span>{following ? t('usrFollowing') : t('usrFollow')}</span>
      </button>
    </ProfileScope>
  );
});

const UserFollowersStatOrb = memo(function UserFollowersStatOrb() {
  const t = useT();
  const count = useSlice('ui.user_follow', (f) => f?.followers_count);
  return <StatOrb value={count} label={t('usrFollowers')} />;
});

const UserPlayAllButton = memo(function UserPlayAllButton() {
  const t = useT();
  const playing = useSlice('ui.user_play', (p) => p?.playing_from ?? false);
  const total = useSlice('ui.user_play', (p) => p?.total ?? 0);

  return (
    <button
      type="button"
      disabled={total === 0}
      onClick={() => void rpc('ui.user_play_all').catch(() => {})}
      className="pp-act-primary"
    >
      <span className="pp-act-primary__ic">
        {playing ? <PauseIcon size={13} /> : <PlayIcon size={13} />}
      </span>
      <span>{playing ? t('pause') : t('plPlayAll')}</span>
    </button>
  );
});

export const UserHeroSection = memo(function UserHeroSection() {
  const t = useT();
  const lang = useLang();
  const chatShown = useSlice('ui.chat_shell', (s) => s?.shown ?? false);
  const hero = useSlice('ui.user_hero', (h) => h);
  const { isArtist, openStudio } = useArtistStudio();
  const [bioOpenFor, setBioOpenFor] = useState<string | null>(null);
  const [editOpen, setEditOpen] = useState(false);
  const heroUrn = hero?.urn ?? null;
  const bioOpen = heroUrn !== null && bioOpenFor === heroUrn;

  const toggleBio = useCallback(() => {
    setBioOpenFor((prev) => (prev === heroUrn ? null : heroUrn));
  }, [heroUrn]);

  if (!hero?.loaded) return null;

  const joined = hero.created_at ? formatDateShort(hero.created_at, lang) : '';

  return (
    <>
      <EntityHero
        bodyDataUi="user-hero"
        glow={hero.glow}
        star={hero.has_star}
        banner={
          hero.banner_raw ? (
            <ProfileBanner key={hero.banner_raw} url={hero.banner_raw} />
          ) : undefined
        }
        media={
          <AvatarArtifact
            name={hero.username}
            avatarRaw={hero.avatar_raw}
            hasStar={hero.has_star}
            tier={hero.star_tier}
            aura={hero.aura}
          />
        }
        badges={
          <>
            <UserTagBadge userId={hero.urn} />
            {hero.verified && <VerifiedBadge title={t('usrVerified')} />}
            {hero.plan && <ProChip plan={hero.plan} />}
            {joined && (
              <span className="ui-hero__chip">
                <CalendarIcon size={11} />
                <span>{joined}</span>
              </span>
            )}
            {hero.location && (
              <span className="ui-hero__chip">
                <GlobeIcon size={11} />
                <span>{hero.location}</span>
              </span>
            )}
            {hero.is_own_profile && (
              <span className="ui-hero__chip ui-hero__chip--accent">
                <SparklesIcon size={11} />
                <span>{t('usrPublicProfile')}</span>
              </span>
            )}
          </>
        }
        title={
          <div>
            <h1>
              <StyledNick
                userId={hero.urn}
                name={hero.username}
                fallbackStyle={hero.has_star ? starTitleStyle(hero.aura) : undefined}
              />
            </h1>
            {hero.full_name && <p className="usr-hero__fullname">{hero.full_name}</p>}
          </div>
        }
        subtitle={
          hero.description ? (
            <button type="button" onClick={toggleBio} className="pp-bio-toggle">
              <p className={bioOpen ? 'pp-bio-text' : 'pp-bio-text is-clamped'}>
                <RichText parts={hero.description_parts} fallback={hero.description} />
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
          hero.web_profiles.length > 0 ? (
            <div className="pp-social-row">
              {hero.web_profiles.map((link) => (
                <button
                  key={link.id}
                  type="button"
                  onClick={() => void rpc('opener.open_url', { url: link.url }).catch(() => {})}
                  className="pp-chip-link"
                >
                  <SocialIcon kind={link.service} size={13} />
                  <span className="pp-chip-link__label">{link.title}</span>
                </button>
              ))}
            </div>
          ) : undefined
        }
        actions={
          <>
            <UserPlayAllButton />
            {!hero.is_own_profile && <UserFollowButton />}
            {!hero.is_own_profile && chatShown && <DirectMessage key={hero.urn} urn={hero.urn} />}
            {!hero.is_own_profile && (
              <button
                type="button"
                aria-pressed={hero.is_pinned}
                onClick={() => void rpc('ui.user_toggle_pin').catch(() => {})}
                className={hero.is_pinned ? 'pp-act-pill is-pinned' : 'pp-act-pill'}
              >
                <PinIcon size={14} />
                <span>{hero.is_pinned ? t('artPinned') : t('artPin')}</span>
              </button>
            )}
            <CopyLinkButton url={hero.permalink_url} />
            <ShareButton kind="user" urn={hero.urn} className="pp-act-pill" />
            {!hero.is_own_profile && (
              <button
                type="button"
                aria-pressed={hero.is_blocked}
                title={hero.is_blocked ? t('artUnblock') : t('artBlockHint')}
                onClick={() => void rpc('ui.user_toggle_block').catch(() => {})}
                className={hero.is_blocked ? 'pp-act-pill is-danger' : 'pp-act-pill'}
              >
                <BanIcon size={14} />
                <span>{hero.is_blocked ? t('artBlocked') : t('artBlock')}</span>
              </button>
            )}
            {hero.is_own_profile && <UploadTrackButton />}
            {hero.is_own_profile && isArtist && (
              <button
                type="button"
                data-ui="profile-studio-btn"
                onClick={openStudio}
                className="pp-act-pill"
              >
                <StudioMarkIcon size={14} />
                <span>{t('studioNav')}</span>
                <OpenExternalIcon size={12} />
              </button>
            )}
            {hero.is_own_profile && (
              <button
                type="button"
                data-ui="profile-edit-btn"
                onClick={() => setEditOpen(true)}
                className="pp-act-pill"
              >
                <span>{t('accEditBtn')}</span>
              </button>
            )}
            {hero.is_own_profile && (
              <button
                type="button"
                data-ui="profile-tags-btn"
                onClick={() => openStar({ tab: 'style' })}
                className="pp-act-pill"
              >
                <PaletteIcon size={14} />
                <span>{t('styleProfileButton')}</span>
              </button>
            )}
            {hero.is_own_profile && hero.has_star && (
              <AuraPicker
                activeId={hero.aura?.id ?? 'aurora'}
                customHex={hero.custom_hex}
                presets={hero.aura_presets}
              />
            )}
          </>
        }
        aside={
          <div className="pp-stats-col">
            <UserFollowersStatOrb />
            <StatOrb value={hero.followings_count} label={t('usrFollowing')} />
            <StatOrb value={hero.track_count} label={t('usrTracks')} />
            <StatOrb value={hero.likes_count} label={t('usrLikes')} />
          </div>
        }
      />
      {hero.is_own_profile && (
        <ProfileEditModal open={editOpen} onClose={() => setEditOpen(false)} />
      )}
    </>
  );
});

const DirectMessage = memo(function DirectMessage({ urn }: { urn: string }) {
  const t = useT();
  const openChat = useOpenChat();
  const [direct] = useState(latestRequest);
  useLayoutEffect(() => direct.invalidate, [direct]);
  return (
    <button
      type="button"
      onClick={() => {
        const current = direct.start();
        void rpc('ui.chat_start_direct', { user_id: urn })
          .then((convId) => {
            if (current()) openChat(convId);
          })
          .catch(() => {
            if (current()) navigate('/chats');
          });
      }}
      className="pp-act-pill"
    >
      <MessageCircleIcon size={14} />
      <span>{t('usrMessage')}</span>
    </button>
  );
});
