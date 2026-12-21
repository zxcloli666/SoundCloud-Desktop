import { memo, type RefObject, useCallback, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { CoverChange } from '../core/gen/rpc';
import { useT } from '../i18n';
import { ImagePlusIcon, imageProxyUrl, ListMusicIcon, PauseIcon, PlayIcon, SafeImg } from '../ui';
import {
  COVER_MIN,
  COVER_TYPES,
  CoverBadge,
  loadCoverImage,
  renderCoverDataUrl,
} from './CoverBadge';
import { type CoverDraft, CoverEditorModal } from './CoverEditorModal';
import './CrateStack.css';

const FAN = [
  { rot: 0, x: 0, y: 0, s: 1, z: 50 },
  { rot: 6, x: 17, y: 7, s: 0.965, z: 40 },
  { rot: -7, x: -17, y: 9, s: 0.95, z: 30 },
  { rot: 11, x: 31, y: 15, s: 0.93, z: 20 },
  { rot: -12, x: -31, y: 17, s: 0.91, z: 10 },
] as const;

const CratePlayOverlay = memo(function CratePlayOverlay() {
  const playing = useSlice('ui.playlist_play', (p) => p?.playing_from ?? false);
  return (
    <span data-scheme="dark" className={playing ? 'pl-crate__ov is-playing' : 'pl-crate__ov'}>
      <span className="pl-crate__disc">
        {playing ? <PauseIcon size={20} /> : <PlayIcon size={20} />}
      </span>
    </span>
  );
});

export const CrateStack = memo(function CrateStack({
  urn,
  title,
  covers,
  trackCount,
  isOwner,
  coverChange,
  inputRef,
}: {
  urn: string;
  title: string;
  covers: ReadonlyArray<string>;
  trackCount: number;
  isOwner: boolean;
  coverChange: CoverChange | null;
  inputRef: RefObject<HTMLInputElement | null>;
}) {
  const t = useT();
  const max = useSlice('ui.perf', (p) => p?.crate_max_layers ?? 5);
  const light = useSlice('ui.perf', (p) => p?.light ?? false);
  const [open, setOpen] = useState(false);
  const [draft, setDraft] = useState<CoverDraft>({ kind: 'loading' });
  const [preview, setPreview] = useState<string | null>(null);
  const pick = useCallback(() => inputRef.current?.click(), [inputRef]);

  const sourceUrl = draft.kind === 'ready' ? draft.source.url : null;
  useEffect(() => {
    if (sourceUrl) return () => URL.revokeObjectURL(sourceUrl);
  }, [sourceUrl]);

  useEffect(() => {
    if (!coverChange) setPreview(null);
  }, [coverChange]);

  const take = async (file: File) => {
    setOpen(true);
    setDraft({ kind: 'loading' });
    try {
      const source = await loadCoverImage(file);
      if (Math.min(source.size.width, source.size.height) < COVER_MIN) {
        URL.revokeObjectURL(source.url);
        setDraft({ kind: 'problem', error: 'plCoverTooSmall' });
        return;
      }
      const side = Math.min(source.size.width, source.size.height);
      setDraft({
        kind: 'ready',
        source,
        frame: { x: source.size.width / 2, y: source.size.height / 2, side },
      });
    } catch {
      setDraft({ kind: 'problem', error: 'plCoverUnreadable' });
    }
  };

  const onSave = () => {
    if (draft.kind !== 'ready') return;
    try {
      const dataUrl = renderCoverDataUrl(draft.source.image, draft.frame);
      setPreview(dataUrl);
      setOpen(false);
      void rpc('library.cover_send', { playlist: urn, image: dataUrl }).catch(() => {});
    } catch {
      setDraft({ kind: 'problem', error: 'plCoverUnreadable' });
    }
  };

  const urls: string[] = [];
  if (preview && coverChange?.phase !== 'failed') urls.push(preview);
  for (const raw of covers) {
    const u = imageProxyUrl(raw, 't500x500');
    if (u && !urls.includes(u) && urls.length < max) urls.push(u);
  }
  const shown = urls.slice(0, max);

  return (
    <div className="pl-cover-wrap">
      <button
        type="button"
        onClick={() => void rpc('ui.playlist_play_all', { shuffle: false }).catch(() => {})}
        aria-label={title}
        className="pl-crate"
      >
        {shown.length === 0 && (
          <div className="pl-crate__empty">
            <ListMusicIcon size={52} />
          </div>
        )}
        {shown.map((url, i) => {
          const f = FAN[Math.min(i, FAN.length - 1)] ?? FAN[0];
          const isFront = i === 0;
          return (
            <div
              key={url}
              className={!light ? 'pl-crate__sleeve is-anim' : 'pl-crate__sleeve'}
              style={{
                zIndex: f.z,
                animationDelay: !light ? `${(shown.length - 1 - i) * 70}ms` : undefined,
              }}
            >
              <div
                className="pl-crate__card"
                data-ui={isFront ? 'artwork' : undefined}
                style={{
                  transform: `rotate(${f.rot}deg) translate(${f.x}px, ${f.y}px) scale(${f.s})`,
                }}
              >
                <SafeImg
                  src={url}
                  alt=""
                  decoding="async"
                  loading="lazy"
                  className={isFront ? 'pl-crate__img is-front' : 'pl-crate__img'}
                  fallback={
                    isFront ? (
                      <div className="pl-crate__empty">
                        <ListMusicIcon size={52} />
                      </div>
                    ) : null
                  }
                />
                {isFront && <CratePlayOverlay />}
              </div>
            </div>
          );
        })}
        <span className="pl-crate__badge">
          <ListMusicIcon size={10} />
          {trackCount}
        </span>
      </button>

      {coverChange && (
        <div className="pl-cov-state" data-scheme="dark">
          <CoverBadge urn={urn} change={coverChange} onPick={pick} />
        </div>
      )}

      {isOwner && (
        <>
          <button
            type="button"
            data-ui="playlist-cover-change"
            data-scheme="dark"
            disabled={coverChange?.phase === 'sending'}
            onClick={pick}
            title={t('plCoverChange')}
            aria-label={t('plCoverChange')}
            className="pl-cov-change"
          >
            <ImagePlusIcon size={16} />
          </button>
          <input
            ref={inputRef}
            type="file"
            accept={COVER_TYPES}
            className="pl-cov-input"
            tabIndex={-1}
            onChange={(e) => {
              const file = e.currentTarget.files?.[0];
              e.currentTarget.value = '';
              if (file) void take(file);
            }}
          />
          <CoverEditorModal
            open={open}
            draft={draft}
            onClose={() => setOpen(false)}
            onPick={pick}
            onFrame={(frame) => setDraft((cur) => (cur.kind === 'ready' ? { ...cur, frame } : cur))}
            onSave={onSave}
          />
        </>
      )}
    </div>
  );
});
