import { memo } from 'react';
import { useSlice } from '../core';
import type { RecapHighlight } from '../core/gen/rpc';
import { useT } from '../i18n';
import { navigate } from '../router';
import { imageProxyUrl, MusicNoteIcon, PauseIcon, PlayIcon, SafeImg } from '../ui';
import type { PreviewTarget } from './useRecapAudio';

export const RecapTrackChip = memo(function RecapTrackChip({
  urn,
  title,
  artistName,
  artworkUrl,
  durationMs,
  highlight,
  meta,
  rank,
  onPreview,
  compact,
}: {
  urn: string;
  title: string;
  artistName: string;
  artworkUrl?: string | null;
  durationMs?: number;
  highlight?: RecapHighlight | null;
  meta?: string;
  rank?: number;
  onPreview?: (target: PreviewTarget) => void;
  compact?: boolean;
}) {
  const t = useT();
  const isPlaying = useSlice(
    'player.preview',
    (p) => p?.kind === 'moment' && p.phase === 'playing' && p.urn === urn,
  );
  const cover = imageProxyUrl(artworkUrl ?? null, 't200x200');

  const handlePreview = (e: React.MouseEvent) => {
    e.stopPropagation();
    onPreview?.({
      urn,
      title,
      artistName,
      artworkUrl: artworkUrl ?? null,
      startMs: highlight?.start_ms ?? 0,
      lengthMs: highlight?.length_ms ?? 20_000,
      durationMs: durationMs ?? null,
    });
  };

  return (
    <div
      className={
        compact
          ? isPlaying
            ? 'rc-tchip is-compact is-playing'
            : 'rc-tchip is-compact'
          : isPlaying
            ? 'rc-tchip is-playing'
            : 'rc-tchip'
      }
      onPointerDown={(e) => e.stopPropagation()}
      onClick={(e) => {
        e.stopPropagation();
        navigate(`/track/${encodeURIComponent(urn)}`);
      }}
      role="button"
      tabIndex={0}
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          e.stopPropagation();
          navigate(`/track/${encodeURIComponent(urn)}`);
        }
      }}
    >
      {typeof rank === 'number' && <span className="rc-tchip__rank">{rank}</span>}
      <div className="rc-tchip__art">
        {cover ? <SafeImg src={cover} alt="" decoding="async" /> : <MusicNoteIcon size={16} />}
      </div>
      <div className="rc-tchip__body">
        <div className="rc-tchip__title">{title}</div>
        <div className="rc-tchip__artist">{artistName}</div>
        {meta && <div className="rc-tchip__meta">{meta}</div>}
      </div>
      {onPreview && (
        <button
          type="button"
          className="rc-tchip__play"
          aria-label={isPlaying ? t('recapStopPreview') : t('recapPreview')}
          onClick={handlePreview}
        >
          {isPlaying ? <PauseIcon size={13} /> : <PlayIcon size={13} />}
        </button>
      )}
    </div>
  );
});
