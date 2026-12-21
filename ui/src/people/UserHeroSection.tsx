import { memo, useCallback, useState } from 'react';
import { useOpenChat } from '../chat/openChat';
import { ShareButton } from '../chat/share/ShareButton';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useLang, useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import { navigate } from '../router';
import { openStar } from '../star';
import { UserTagBadge } from '../tags/UserTagBadge';
import {
  BanIcon,
  CalendarIcon,
  ChevronDownIcon,
  EntityHero,
  formatDateShort,
  GlobeIcon,
  MessageCircleIcon,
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
  const count = useSlice('ui.user_follow', (f) => f?.followersCount);
  return <StatOrb value={count} label={t('usrFollowers')} />;
});

const UserPlayAllButton = memo(function UserPlayAllButton() {
  const t = useT();
  const playing = useSlice('ui.user_play', (p) => p?.playingFrom ?? false);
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
  const openChat = useOpenChat();
  const chatShown = useSlice('ui.chat_shell', (s) => s?.shown ?? false);
  const hero = useSlice('ui.user_hero', (h) => h);
  const [bioOpenFor, setBioOpenFor] = useState<string | null>(null);
  const heroUrn = hero?.urn ?? null;
  const bioOpen = heroUrn !== null && bioOpenFor === heroUrn;

  const toggleBio = useCallback(() => {
    setBioOpenFor((prev) => (prev === heroUrn ? null : heroUrn));
  }, [heroUrn]);

  if (!hero?.loaded) return null;

  const joined = hero.createdAt ? formatDateShort(hero.createdAt, lang) : '';

  return (
    <EntityHero
      bodyDataUi="user-hero"
      glow={hero.glow}
      star={hero.hasStar}
      banner={
        hero.bannerRaw ? <ProfileBanner key={hero.bannerRaw} url={hero.bannerRaw} /> : undefined
      }
      media={
        <AvatarArtifact
          name={hero.username}
          avatarRaw={hero.avatarRaw}
          hasStar={hero.hasStar}
          tier={hero.starTier}
          aura={hero.aura}
        />
      }
      badges={
        <>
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
          {hero.isOwnProfile && (
            <span className="ui-hero__chip ui-hero__chip--accent">
              <SparklesIcon size={11} />
              <span>{t('usrPublicProfile')}</span>
            </span>
          )}
        </>
      }
      title={
        <div>
          <div style={{ display: 'flex', alignItems: 'center', gap: 10, flexWrap: 'wrap' }}>
            <h1>
              <StyledNick
                userId={hero.urn}
                name={hero.username}
                fallbackStyle={hero.hasStar ? starTitleStyle(hero.aura) : undefined}
              />
            </h1>
            <UserTagBadge userId={hero.urn} />
          </div>
          {hero.fullName && <p className="usr-hero__fullname">{hero.fullName}</p>}
        </div>
      }
      subtitle={
        hero.description ? (
          <button type="button" onClick={toggleBio} className="pp-bio-toggle">
            <p className={bioOpen ? 'pp-bio-text' : 'pp-bio-text is-clamped'}>
              <RichText parts={hero.descriptionParts} fallback={hero.description} />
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
        hero.webProfiles.length > 0 ? (
          <div className="pp-social-row">
            {hero.webProfiles.map((link) => (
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
          {!hero.isOwnProfile && <UserFollowButton />}
          {!hero.isOwnProfile && chatShown && (
            <button
              type="button"
              onClick={() => {
                void rpc('ui.chat_start_direct', { userId: hero.urn })
                  .then((convId) => openChat(convId))
                  .catch(() => navigate('/chats'));
              }}
              className="pp-act-pill"
            >
              <MessageCircleIcon size={14} />
              <span>{t('usrMessage')}</span>
            </button>
          )}
          {!hero.isOwnProfile && (
            <button
              type="button"
              aria-pressed={hero.isPinned}
              onClick={() => void rpc('ui.user_toggle_pin').catch(() => {})}
              className={hero.isPinned ? 'pp-act-pill is-pinned' : 'pp-act-pill'}
            >
              <PinIcon size={14} />
              <span>{hero.isPinned ? t('artPinned') : t('artPin')}</span>
            </button>
          )}
          <CopyLinkButton url={hero.permalinkUrl} />
          <ShareButton kind="user" urn={hero.urn} className="pp-act-pill" />
          {!hero.isOwnProfile && (
            <button
              type="button"
              aria-pressed={hero.isBlocked}
              title={hero.isBlocked ? t('artUnblock') : t('artBlockHint')}
              onClick={() => void rpc('ui.user_toggle_block').catch(() => {})}
              className={hero.isBlocked ? 'pp-act-pill is-danger' : 'pp-act-pill'}
            >
              <BanIcon size={14} />
              <span>{hero.isBlocked ? t('artBlocked') : t('artBlock')}</span>
            </button>
          )}
          {hero.isOwnProfile && <UploadTrackButton />}
          {hero.isOwnProfile && (
            <button
              type="button"
              data-ui="profile-tags-btn"
              onClick={() => openStar({ tab: 'tags' })}
              className="pp-act-pill"
            >
              <SparklesIcon size={14} />
              <span>{t('shopTagsButton')}</span>
            </button>
          )}
          {hero.isOwnProfile && hero.hasStar && (
            <AuraPicker
              activeId={hero.aura?.id ?? 'aurora'}
              customHex={hero.customHex}
              presets={hero.auraPresets}
            />
          )}
        </>
      }
      aside={
        <div className="pp-stats-col">
          <UserFollowersStatOrb />
          <StatOrb value={hero.followingsCount} label={t('usrFollowing')} />
          <StatOrb value={hero.trackCount} label={t('usrTracks')} />
          <StatOrb value={hero.likesCount} label={t('usrLikes')} />
        </div>
      }
    />
  );
});
