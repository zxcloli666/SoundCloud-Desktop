import { memo } from 'react';
import { useT } from '../i18n';
import {
  Button,
  CloseIcon,
  formatRelativeAge,
  imageProxyUrl,
  MusicNoteIcon,
  PlayIcon,
  SafeImg,
  SearchIcon,
  TrashIcon,
} from '../ui';
import {
  clearRecognizeHistory,
  playRecognizedTrack,
  removeRecognizeHistory,
  searchRecognizedOnSoundCloud,
} from './actions';
import { matchArtwork, matchProvider, matchUrn, type RecognizeHistoryItem } from './types';
import './RecognizeHistoryList.css';

type Props = {
  items: readonly RecognizeHistoryItem[];
  onClose: () => void;
};

export const RecognizeHistoryList = memo(function RecognizeHistoryList({ items, onClose }: Props) {
  const t = useT();

  if (items.length === 0) {
    return (
      <div className="rec-history-empty" data-ui="recognize-history">
        <MusicNoteIcon size={24} />
        <p>{t('recHistoryEmpty')}</p>
      </div>
    );
  }

  return (
    <div className="rec-history" data-ui="recognize-history">
      <div className="rec-history__head">
        <span className="rec-history__count">{items.length}</span>
        <Button
          variant="ghost"
          size="xs"
          icon={<TrashIcon size={12} />}
          onClick={() => {
            void clearRecognizeHistory().catch(() => {});
          }}
        >
          {t('recHistoryClear')}
        </Button>
      </div>
      <div className="rec-history__list">
        {items.map((item) => {
          const match = item.result;
          const urn = matchUrn(match);
          const rawArt = matchArtwork(match);
          const art = rawArt ? imageProxyUrl(rawArt, 't200x200') : null;
          const provider = matchProvider(match);
          const age =
            item.recognized_at_ms > 0
              ? formatRelativeAge(new Date(item.recognized_at_ms).toISOString())
              : null;
          return (
            <div key={item.id} className="rec-history__row">
              <button
                type="button"
                className="rec-history__main"
                onClick={() => {
                  if (urn) {
                    void playRecognizedTrack(urn).catch(() => {});
                  } else {
                    searchRecognizedOnSoundCloud(match.artist, match.title);
                  }
                  onClose();
                }}
              >
                <span className="rec-history__art">
                  <SafeImg
                    src={art}
                    alt={match.title}
                    className="rec-history__img"
                    fallback={<MusicNoteIcon size={16} />}
                  />
                  <span className="rec-history__play" aria-hidden="true">
                    {urn ? <PlayIcon size={12} /> : <SearchIcon size={12} />}
                  </span>
                </span>
                <span className="rec-history__info">
                  <span className="rec-history__title">{match.title}</span>
                  <span className="rec-history__sub">
                    <span>{match.artist}</span>
                    <span className="rec-history__dot">·</span>
                    <span>
                      {provider === 'soundcloud' ? t('recBadgeSoundCloud') : t('recBadgeShazam')}
                    </span>
                    {age && (
                      <>
                        <span className="rec-history__dot">·</span>
                        <span>{age}</span>
                      </>
                    )}
                  </span>
                </span>
              </button>
              <button
                type="button"
                className="rec-history__del"
                aria-label={t('recHistoryRemove')}
                onClick={() => {
                  void removeRecognizeHistory(item.id).catch(() => {});
                }}
              >
                <CloseIcon size={12} />
              </button>
            </div>
          );
        })}
      </div>
    </div>
  );
});
