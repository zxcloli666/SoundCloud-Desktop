import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { LyricLine, PlayerClock, TrackLyricsTab } from '../core/gen/rpc';
import * as store from '../core/store';
import { useT } from '../i18n';
import {
  Button,
  CloseIcon,
  extrapolatePosition,
  IconButton,
  PencilIcon,
  RefreshIcon,
  RotateCcwIcon,
  Segmented,
} from '../ui';
import { TrackLyricsAttach } from './TrackLyricsAttach';
import { TimedCommentsView } from './TrackLyricsTimed';
import './TrackLyrics.css';

const FALLBACK_SPAN = 3.2;

function lineState(index: number, activeIndex: number): string {
  if (activeIndex < 0) return 'next';
  if (index === activeIndex) return 'active';
  if (index === activeIndex - 1) return 'past-near';
  if (index === activeIndex + 1) return 'next-near';
  return index < activeIndex ? 'past' : 'next';
}

const SyncedLines = memo(function SyncedLines({
  urn,
  lines,
  offset,
}: {
  urn: string;
  lines: ReadonlyArray<LyricLine>;
  offset: number;
}) {
  const activeIndex = useSlice('lyrics.active', (a) => (a?.track === urn ? (a.line ?? -1) : -1));
  const listRef = useRef<HTMLDivElement | null>(null);
  const activeRef = useRef<HTMLButtonElement | null>(null);

  useEffect(() => {
    if (activeIndex < 0) return;
    const el = activeRef.current;
    const container = listRef.current;
    if (!el || !container) return;
    const target = el.offsetTop - container.clientHeight * 0.36;
    container.scrollTo({ top: Math.max(0, target), behavior: 'smooth' });
  }, [activeIndex]);

  useEffect(() => {
    if (activeIndex < 0) return;
    const line = lines[activeIndex];
    const el = activeRef.current;
    if (!line || !el) return;
    const next = lines[activeIndex + 1];
    const span = Math.max(0.4, line.duration ?? (next ? next.time - line.time : FALLBACK_SPAN));
    let raf = 0;
    const paint = () => {
      if (document.visibilityState !== 'hidden') {
        const clock = store.get('player.clock') as PlayerClock | undefined;
        const pos = extrapolatePosition(clock, 0) + offset;
        const p = Math.max(0, Math.min(1, (pos - line.time) / span));
        el.style.setProperty('--lyric-progress', `${(p * 100).toFixed(1)}%`);
        el.style.setProperty('--char-progress', p.toFixed(3));
      }
      raf = requestAnimationFrame(paint);
    };
    raf = requestAnimationFrame(paint);
    return () => cancelAnimationFrame(raf);
  }, [activeIndex, lines, offset]);

  const seek = useCallback(
    (sec: number) => {
      void rpc('ui.track_seek', { seconds: Math.max(0, sec - offset) }).catch(() => {});
    },
    [offset],
  );

  return (
    <div ref={listRef} className="tr-lyrics__scroll">
      {lines.map((line, index) => {
        const state = lineState(index, activeIndex);
        const isActive = state === 'active';
        if (line.pause) {
          return (
            <button
              key={`p-${index}-${line.time}`}
              ref={isActive ? activeRef : undefined}
              type="button"
              data-ui="lyrics-line"
              data-state={state}
              className="lyric-line tr-lyric-line is-pause"
              onClick={() => seek(line.time)}
            >
              <span className="lyric-pause-track">
                <span className="lyric-pause-bar" />
              </span>
            </button>
          );
        }
        return (
          <button
            key={`l-${index}-${line.time}`}
            ref={isActive ? activeRef : undefined}
            type="button"
            data-ui="lyrics-line"
            data-state={state}
            className="lyric-line tr-lyric-line"
            onClick={() => seek(line.time)}
          >
            <span className="lyric-fill">{line.text}</span>
          </button>
        );
      })}
    </div>
  );
});

export const TrackLyricsSection = memo(function TrackLyricsSection() {
  const t = useT();
  const view = useSlice('ui.track_lyrics', (v) => v);
  const urn = view?.urn ?? '';
  const open = view?.open ?? false;
  const tab = view?.tab ?? 'lyrics';
  const entry = useSlice(
    (urn && open ? `lyrics:${urn}` : 'lyrics:') as `lyrics:${string}`,
    (e) => e,
  );
  const [editing, setEditing] = useState(false);

  useEffect(() => {
    if (urn || !open) setEditing(false);
  }, [urn, open]);

  if (!open || !urn) return null;

  const setTab = (next: TrackLyricsTab) => {
    void rpc('ui.track_set_lyrics_open', { open: true, tab: next }).catch(() => {});
  };
  const close = () => {
    void rpc('ui.track_set_lyrics_open', { open: false, tab: null }).catch(() => {});
  };
  const offset = entry?.offset ?? 0;

  return (
    <section data-ui="lyrics" className="tr-lyrics">
      <div className="tr-lyrics__head">
        <Segmented
          value={tab}
          onChange={setTab}
          ariaLabel={t('trLyrics')}
          options={[
            { value: 'lyrics', label: t('trLyrics') },
            { value: 'comments', label: t('trTimedComments') },
          ]}
        />

        <div className="tr-lyrics__tools">
          {tab === 'lyrics' && entry?.own && (
            <span data-ui="lyrics-own" className="tr-lyrics__badge">
              {t('trLyricsOwn')}
            </span>
          )}
          {tab === 'lyrics' && entry?.status === 'synced' && (
            <div data-ui="lyrics-offset" className="tr-offset">
              <button
                type="button"
                className="tr-offset__btn"
                onClick={() =>
                  void rpc('lyrics.step_offset', { urn, direction: -1 }).catch(() => {})
                }
              >
                -0.5s
              </button>
              <button
                type="button"
                title={t('trLyricsOffsetReset')}
                className="tr-offset__val"
                onClick={() => void rpc('lyrics.set_offset', { urn, seconds: 0 }).catch(() => {})}
              >
                {offset >= 0 ? `+${offset.toFixed(1)}s` : `${offset.toFixed(1)}s`}
              </button>
              <button
                type="button"
                className="tr-offset__btn"
                onClick={() =>
                  void rpc('lyrics.step_offset', { urn, direction: 1 }).catch(() => {})
                }
              >
                +0.5s
              </button>
            </div>
          )}
          {tab === 'lyrics' && entry?.own && (
            <IconButton
              variant="ghost"
              size="sm"
              aria-label={t('trLyricsReset')}
              title={t('trLyricsReset')}
              icon={<RotateCcwIcon size={13} />}
              onClick={() => void rpc('lyrics.reset', { urn }).catch(() => {})}
            />
          )}
          {tab === 'lyrics' && (
            <IconButton
              variant="ghost"
              size="sm"
              aria-label={t('trLyricsEdit')}
              title={t('trLyricsEdit')}
              icon={<PencilIcon size={13} />}
              onClick={() => setEditing((v) => !v)}
            />
          )}
          <IconButton
            variant="ghost"
            size="sm"
            aria-label={t('trLyricsClose')}
            title={t('trLyricsClose')}
            icon={<CloseIcon size={12} />}
            onClick={close}
          />
        </div>
      </div>

      {editing ? (
        <TrackLyricsAttach
          urn={urn}
          initialTab={entry?.edit ?? 'find'}
          onClose={() => setEditing(false)}
        />
      ) : tab === 'comments' ? (
        <TimedCommentsView urn={urn} />
      ) : !entry || entry.status === 'loading' ? (
        <p className="tr-lyrics__hint">{t('trLyricsLoading')}</p>
      ) : entry.status === 'pending' ? (
        <div className="tr-lyrics__empty">
          <p className="tr-lyrics__hint">{t('trLyricsPending')}</p>
          <Button variant="ghost" size="sm" onClick={() => setEditing(true)}>
            {t('trLyricsEdit')}
          </Button>
        </div>
      ) : entry.status === 'error' ? (
        <div className="tr-lyrics__empty">
          <p className="tr-lyrics__hint">{t('trLyricsError')}</p>
          <Button
            variant="ghost"
            size="sm"
            icon={<RefreshIcon size={13} />}
            onClick={() => void rpc('ui.track_retry', { scope: 'lyrics' }).catch(() => {})}
          >
            {t('retry')}
          </Button>
        </div>
      ) : entry.status === 'synced' ? (
        <SyncedLines urn={urn} lines={entry.lines} offset={offset} />
      ) : entry.status === 'plain' && entry.plain ? (
        <div className="tr-lyrics__scroll">
          <p className="tr-lyrics__plain">{entry.plain}</p>
        </div>
      ) : (
        <div className="tr-lyrics__empty">
          <p className="tr-lyrics__hint">{t('trLyricsEmpty')}</p>
          <Button variant="default" size="sm" onClick={() => setEditing(true)}>
            {t('trLyricsEdit')}
          </Button>
        </div>
      )}
    </section>
  );
});
