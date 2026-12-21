import { memo, useCallback, useMemo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { openTrackMenu } from '../menu';
import { Link, navigate } from '../router';
import { openStar } from '../star';
import {
  Avatar,
  Button,
  Card,
  CheckIcon,
  ChevronRightIcon,
  formatRelativeAge,
  imageProxyUrl,
  LockIcon,
  Shelf,
  Skeleton,
  SparklesIcon,
  StarIcon,
} from '../ui';
import { CardLikeLeaf } from './ArchiveStation';
import { ReleaseActions } from './HomeShelf';
import './ReleasesShelf.css';

const TEASER_HUES = [18, 200, 285, 150, 340];
const EMPTY_URNS: string[] = [];

const BigReleaseCard = memo(function BigReleaseCard({
  urn,
  heard,
}: {
  urn: string;
  heard: boolean;
}) {
  const t = useT();
  const track = useSlice(`track:${urn}`, (tr) => tr);
  const active = useSlice('player.now', (n) => n?.track === urn);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing && n.track === urn));

  const cover = imageProxyUrl(track?.artwork_url ?? track?.user.avatar_url, 't300x300');
  const title = track?.display.title || track?.title || '';
  const subtitle = track?.display.artist_line || track?.user.username || '';
  const primaryArtistId = track?.enrichment?.primary_artist?.id?.trim();
  const artistRoute = primaryArtistId
    ? `/artist/${encodeURIComponent(primaryArtistId)}`
    : track?.user.urn
      ? `/user/${encodeURIComponent(track.user.urn)}`
      : null;
  const age = formatRelativeAge(track?.created_at ?? track?.release_date);

  const onOpen = useCallback(() => {
    void rpc('ui.home_play_shelf', { shelf: 'releases', urn }).catch(() => {});
  }, [urn]);

  const onTitleClick = useCallback(() => {
    navigate(`/track/${encodeURIComponent(urn)}`);
  }, [urn]);

  const onSubtitleClick = useCallback(() => {
    if (artistRoute) navigate(artistRoute);
  }, [artistRoute]);

  return (
    <Card
      size="lg"
      dataUi="track-card"
      scrollKey={urn}
      cover={cover}
      title={title}
      subtitle={subtitle}
      active={active}
      playing={playing}
      dimmed={heard && !active}
      glow={!heard}
      onOpen={onOpen}
      onTitleClick={onTitleClick}
      onSubtitleClick={artistRoute ? onSubtitleClick : undefined}
      onContextMenu={(e) => openTrackMenu(e, { urn, surface: 'home' })}
      topLeft={
        heard ? (
          <span data-scheme="dark" title={t('homeReleaseHeard')} className="hx-rel-heard">
            <CheckIcon size={12} />
          </span>
        ) : (
          <span className="hx-rel-new">{t('homeReleaseNew')}</span>
        )
      }
      bottomLeft={
        age ? (
          <span data-scheme="dark" className="hx-dur">
            {age}
          </span>
        ) : undefined
      }
      footerLeft={<Avatar src={track?.user.avatar_url} alt={subtitle} size={20} />}
      footerRight={<CardLikeLeaf urn={urn} />}
    />
  );
});

export const ReleasesShelf = memo(function ReleasesShelf() {
  const t = useT();
  const rel = useSlice('ui.home_releases', (r) => r);
  const heardList = rel?.heard ?? EMPTY_URNS;
  const heardSet = useMemo(() => new Set(heardList), [heardList]);
  const getKey = useCallback((urn: string) => urn, []);
  const renderItem = useCallback(
    (urn: string) => <BigReleaseCard urn={urn} heard={heardSet.has(urn)} />,
    [heardSet],
  );

  if (rel?.locked) {
    return (
      <section className="hx-rel-locked">
        <div aria-hidden="true" className="hx-rel-locked__bg">
          {TEASER_HUES.map((hue) => (
            <div key={hue} className="hx-rel-locked__card">
              <div
                className="hx-rel-locked__art"
                style={{
                  background: `linear-gradient(135deg, hsl(${hue} 70% 58%), hsl(${hue + 50} 60% 38%))`,
                }}
              />
            </div>
          ))}
        </div>
        <div className="hx-rel-locked__veil">
          <span className="hx-rel-locked__icon" aria-hidden="true">
            <LockIcon size={18} />
          </span>
          <h3 className="hx-rel-locked__title">
            <SparklesIcon size={16} />
            {t('homeReleasesTitle')}
          </h3>
          <p className="hx-rel-locked__desc">{t('homeReleasesLockedWhy')}</p>
          <Button
            variant="primary"
            size="sm"
            icon={<StarIcon size={13} filled />}
            onClick={() => openStar({ intent: 'buy' })}
          >
            {t('star')}
          </Button>
        </div>
      </section>
    );
  }

  const urns = rel?.urns ?? EMPTY_URNS;
  if (!rel?.loading && !rel?.error && urns.length === 0) return null;

  return (
    <section className="hx-rel">
      <div className="hx-rel__head">
        <span className="hx-rel__badge" aria-hidden="true">
          <SparklesIcon size={15} />
        </span>
        <div className="hx-rel__titles">
          <h2 className="hx-heading">
            {t('homeReleasesTitle')}
            {(rel?.unheard ?? 0) > 0 && <span className="hx-rel__pill">{rel?.unheard}</span>}
          </h2>
          <p className="hx-sub">{t('homeReleasesWhy')}</p>
        </div>
        <span className="hs-spacer" />
        <ReleaseActions count={urns.length} />
        <Link to="/library" className="hx-see-all">
          {t('homeSeeAll')}
          <ChevronRightIcon size={14} />
        </Link>
      </div>
      {rel?.error ? (
        <div data-ui="sync-notice" className="hs-notice">
          <span>{t('homeLoadFailed')}</span>
          <button
            type="button"
            className="hs-notice__btn"
            onClick={() => void rpc('ui.home_refresh_shelf', { shelf: 'releases' }).catch(() => {})}
          >
            {t('retry')}
          </button>
        </div>
      ) : rel?.loading && urns.length === 0 ? (
        <div className="hs-skels" aria-hidden="true">
          {Array.from({ length: 6 }, (_, i) => (
            <div key={i} className="hx-skel-lg">
              <Skeleton width={188} height={188} radius={22} />
              <Skeleton width={132} height={14} radius={4} />
            </div>
          ))}
        </div>
      ) : (
        <Shelf
          items={urns}
          itemWidth={188}
          gap={16}
          getKey={getKey}
          renderItem={renderItem}
          prevLabel={t('homeScrollPrev')}
          nextLabel={t('homeScrollNext')}
        />
      )}
    </section>
  );
});
