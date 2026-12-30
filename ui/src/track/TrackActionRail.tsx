import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { ShareButton } from '../chat/share/ShareButton';
import { rpc, useSlice } from '../core';
import type { ExportEffects, TrackHeroView } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  CheckIcon,
  DownloadIcon,
  ExportPopover,
  formatCount,
  GlobeIcon,
  HardDriveIcon,
  HeartIcon,
  LinkIcon,
  ListStartIcon,
  LockIcon,
  LyricsIcon,
  PauseIcon,
  PencilIcon,
  PlayIcon,
  PlaylistAddIcon,
  SparklesIcon,
  TrashIcon,
  useCurrentExportEffects,
} from '../ui';
import { MomentReactionButton } from './MomentReactionButton';
import './TrackActionRail.css';

const TrackPlayPill = memo(function TrackPlayPill() {
  const t = useT();
  const isPlaying = useSlice('ui.track_play', (p) => p?.is_playing ?? false);

  return (
    <button
      type="button"
      data-ui="play-button"
      onClick={() => void rpc('ui.track_play').catch(() => {})}
      className="tr-play-pill"
    >
      <span className="tr-play-pill__well">
        {isPlaying ? <PauseIcon size={13} /> : <PlayIcon size={13} />}
      </span>
      <span>{isPlaying ? t('trPause') : t('trPlay')}</span>
    </button>
  );
});

const TrackLikeChips = memo(function TrackLikeChips() {
  const t = useT();
  const like = useSlice('ui.track_like', (v) => v);
  const liked = like?.liked ?? false;
  const superliked = like?.superliked ?? false;
  const count = like?.likes_count;

  return (
    <>
      <button
        type="button"
        data-ui="like-button"
        data-active={liked ? 'true' : undefined}
        aria-label={liked ? t('trUnlike') : t('trLike')}
        onClick={() => void rpc('ui.track_toggle_like').catch(() => {})}
        className={liked ? 'tr-chip-btn is-liked' : 'tr-chip-btn'}
      >
        <HeartIcon size={15} filled={liked} />
        <span className="tr-chip-btn__num">{count != null ? formatCount(count) : t('trLike')}</span>
      </button>

      <button
        type="button"
        data-active={superliked ? 'true' : undefined}
        aria-label={superliked ? t('trRemoveSuperlike') : t('trSuperlike')}
        onClick={() => void rpc('ui.track_toggle_superlike').catch(() => {})}
        className={superliked ? 'tr-chip-btn tr-chip-btn--super is-super' : 'tr-chip-btn'}
      >
        <SparklesIcon size={15} />
        <span>{t('trSuperlike')}</span>
      </button>
    </>
  );
});

const TrackLyricsToggle = memo(function TrackLyricsToggle() {
  const t = useT();
  const open = useSlice('ui.track_lyrics', (l) => l?.open ?? false);
  return (
    <button
      type="button"
      data-active={open ? 'true' : undefined}
      title={t('trLyrics')}
      aria-label={t('trLyrics')}
      onClick={() =>
        void rpc('ui.track_set_lyrics_open', { open: !open, tab: 'lyrics' }).catch(() => {})
      }
      className={open ? 'tr-rail-btn is-active' : 'tr-rail-btn'}
    >
      <LyricsIcon size={15} />
    </button>
  );
});

const TrackSaveButtons = memo(function TrackSaveButtons({ urn }: { urn: string }) {
  const t = useT();
  const inPlaylist = useSlice('ui.track_like', (v) => v?.in_playlist ?? false);
  const savedOffline = useSlice('ui.track_like', (v) => v?.saved_offline ?? false);
  const currentEffects = useCurrentExportEffects();
  const [downloadOpen, setDownloadOpen] = useState(false);
  const downloadRef = useRef<HTMLButtonElement | null>(null);

  const onDownload = useCallback((_format: 'm4a' | 'mp3', effects?: ExportEffects) => {
    void rpc('ui.track_save', effects ? { effects } : null).catch(() => {});
  }, []);

  return (
    <>
      <button
        type="button"
        title={t('trAddToPlaylist')}
        aria-label={t('trAddToPlaylist')}
        onClick={() => void rpc('ui.open_playlist_picker', { urn }).catch(() => {})}
        className={inPlaylist ? 'tr-rail-btn is-active' : 'tr-rail-btn'}
      >
        <PlaylistAddIcon size={15} />
      </button>
      <ShareButton kind="track" urn={urn} compact className="tr-rail-btn" />
      <button
        type="button"
        title={t('trPlayNext')}
        aria-label={t('trPlayNext')}
        onClick={() => void rpc('ui.track_play_next').catch(() => {})}
        className="tr-rail-btn"
      >
        <ListStartIcon size={15} />
      </button>
      <button
        type="button"
        title={savedOffline ? t('trRemoveOffline') : t('trSaveOffline')}
        aria-label={savedOffline ? t('trRemoveOffline') : t('trSaveOffline')}
        onClick={() => void rpc('ui.track_save_offline').catch(() => {})}
        className={savedOffline ? 'tr-rail-btn is-active' : 'tr-rail-btn'}
      >
        <HardDriveIcon size={15} />
      </button>
      <button
        ref={downloadRef}
        type="button"
        title={t('trDownload')}
        aria-label={t('trDownload')}
        onClick={() => {
          if (currentEffects) {
            setDownloadOpen((v) => !v);
          } else {
            void rpc('ui.track_download', {}).catch(() => {});
          }
        }}
        className="tr-rail-btn"
      >
        <DownloadIcon size={15} />
      </button>
      <ExportPopover
        open={downloadOpen}
        anchorRef={downloadRef}
        title={t('trDownload')}
        showFormat={false}
        onClose={() => setDownloadOpen(false)}
        onExport={onDownload}
      />
    </>
  );
});

export const TrackActionRail = memo(function TrackActionRail({
  hero,
  onEdit,
  onDelete,
}: {
  hero: TrackHeroView;
  onEdit: () => void;
  onDelete: () => void;
}) {
  const t = useT();
  const [copied, setCopied] = useState(false);
  const timerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    };
  }, []);

  const onCopy = useCallback(() => {
    const link = hero.permalink_url;
    if (!link) return;
    navigator.clipboard
      ?.writeText(link)
      .then(() => {
        setCopied(true);
        if (timerRef.current !== null) window.clearTimeout(timerRef.current);
        timerRef.current = window.setTimeout(() => setCopied(false), 1600);
      })
      .catch(() => {});
  }, [hero.permalink_url]);

  const urn = hero.urn ?? '';
  const isPrivate = hero.sharing === 'private';

  return (
    <div className="tr-actions">
      <TrackPlayPill />
      <TrackLikeChips />

      <div className="tr-rail">
        <TrackLyricsToggle />
        <MomentReactionButton />
        <span className="tr-rail__sep" aria-hidden="true" />
        <TrackSaveButtons urn={urn} />
        {hero.permalink_url && (
          <button
            type="button"
            title={copied ? t('copied') : t('copyLink')}
            aria-label={t('copyLink')}
            onClick={onCopy}
            className={copied ? 'tr-rail-btn is-ok' : 'tr-rail-btn'}
          >
            {copied ? <CheckIcon size={14} /> : <LinkIcon size={14} />}
          </button>
        )}
        {hero.is_owner && (
          <>
            <span className="tr-rail__sep" aria-hidden="true" />
            <button
              type="button"
              title={t('trEdit')}
              aria-label={t('trEdit')}
              onClick={onEdit}
              className="tr-rail-btn"
            >
              <PencilIcon size={14} />
            </button>
            <button
              type="button"
              title={isPrivate ? t('plMakePublic') : t('plMakePrivate')}
              aria-label={isPrivate ? t('plMakePublic') : t('plMakePrivate')}
              onClick={() =>
                void rpc('ui.track_set_sharing', {
                  sharing: isPrivate ? 'public' : 'private',
                }).catch(() => {})
              }
              className="tr-rail-btn"
            >
              {isPrivate ? <LockIcon size={14} /> : <GlobeIcon size={14} />}
            </button>
            <button
              type="button"
              title={t('trDelete')}
              aria-label={t('trDelete')}
              onClick={onDelete}
              className="tr-rail-btn tr-rail-btn--danger"
            >
              <TrashIcon size={14} />
            </button>
          </>
        )}
      </div>
    </div>
  );
});
