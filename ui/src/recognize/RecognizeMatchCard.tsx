import { memo } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import {
  Button,
  HeartIcon,
  IconButton,
  imageProxyUrl,
  ListPlusIcon,
  MusicNoteIcon,
  OpenExternalIcon,
  PlayIcon,
  SafeImg,
  SearchIcon,
} from '../ui';
import {
  openRecognizedTrack,
  openShazamUrl,
  playRecognizedTrack,
  queueRecognizedTrack,
  searchRecognizedOnSoundCloud,
  toggleRecognizedLike,
} from './actions';
import { matchArtwork, matchProvider, matchUrn, type RecognizeMatch } from './types';

type Props = {
  match: RecognizeMatch;
  onListenAgain: () => void;
  onClose: () => void;
};

const LikeAction = memo(function LikeAction({ urn }: { urn: string }) {
  const t = useT();
  const liked = useSlice(`reaction:${urn}`, (r) => r?.liked ?? false);

  return (
    <IconButton
      variant="subtle"
      active={liked}
      size="md"
      aria-label={liked ? t('recUnlike') : t('recLike')}
      title={liked ? t('recUnlike') : t('recLike')}
      icon={<HeartIcon size={15} filled={liked} />}
      onClick={() => {
        void toggleRecognizedLike(urn, !liked).catch(() => {});
      }}
    />
  );
});

export const RecognizeMatchCard = memo(function RecognizeMatchCard({
  match,
  onListenAgain,
  onClose,
}: Props) {
  const t = useT();
  const urn = matchUrn(match);
  const rawArt = matchArtwork(match);
  const art = rawArt ? imageProxyUrl(rawArt, 't300x300') : null;
  const provider = matchProvider(match);

  return (
    <div className="rec-match" data-ui="recognize-result" data-provider={provider}>
      <div className="rec-match__hero">
        <div className="rec-match__cover">
          <SafeImg
            src={art}
            alt={match.title}
            className="rec-match__img"
            fallback={
              <span className="rec-match__fallback">
                <MusicNoteIcon size={28} />
              </span>
            }
          />
        </div>
        <div className="rec-match__meta">
          <span className="rec-badge" data-provider={provider}>
            {provider === 'soundcloud' ? t('recBadgeSoundCloud') : t('recBadgeShazam')}
          </span>
          <h3 className="rec-match__title">{match.title}</h3>
          <p className="rec-match__artist">{match.artist}</p>
        </div>
      </div>

      <div className="rec-match__actions">
        {urn ? (
          <>
            <Button
              variant="primary"
              size="md"
              pill
              icon={<PlayIcon size={13} />}
              onClick={() => {
                void playRecognizedTrack(urn).catch(() => {});
                onClose();
              }}
            >
              {t('recPlay')}
            </Button>
            <Button
              variant="default"
              size="md"
              pill
              icon={<ListPlusIcon size={14} />}
              onClick={() => {
                void queueRecognizedTrack(urn).catch(() => {});
              }}
            >
              {t('recQueue')}
            </Button>
            <LikeAction urn={urn} />
            <IconButton
              variant="subtle"
              size="md"
              aria-label={t('recOpenTrack')}
              title={t('recOpenTrack')}
              icon={<OpenExternalIcon size={14} />}
              onClick={() => {
                openRecognizedTrack(urn);
                onClose();
              }}
            />
          </>
        ) : (
          <>
            <Button
              variant="primary"
              size="md"
              pill
              icon={<SearchIcon size={14} />}
              onClick={() => {
                searchRecognizedOnSoundCloud(match.artist, match.title);
                onClose();
              }}
            >
              {t('recSearchSc')}
            </Button>
            {match.shazam_url && (
              <Button
                variant="default"
                size="md"
                pill
                icon={<OpenExternalIcon size={14} />}
                onClick={() => {
                  if (match.shazam_url) {
                    void openShazamUrl(match.shazam_url).catch(() => {});
                  }
                }}
              >
                {t('recOpenShazam')}
              </Button>
            )}
          </>
        )}
      </div>

      <div className="rec-match__again">
        <Button variant="ghost" size="sm" onClick={onListenAgain}>
          {t('recListenAgain')}
        </Button>
      </div>
    </div>
  );
});
