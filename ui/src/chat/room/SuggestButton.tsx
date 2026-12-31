import { memo, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { RoomSuggestTrackView } from '../../core/gen/rpc';
import { latestRequest } from '../../core/latestRequest';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { imageProxyUrl, ListPlusIcon, LoaderIcon, MusicNoteIcon, SearchIcon } from '../../ui';
import { RoomPopover } from './RoomPopover';

const SuggestThumb = memo(function SuggestThumb({ src }: { src: string | null }) {
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  if (!src || brokenSrc === src) {
    return <MusicNoteIcon size={14} />;
  }
  return <img src={src} alt="" decoding="async" onError={() => setBrokenSrc(src)} />;
});

const SuggestSearch = memo(function SuggestSearch() {
  const t = useT();
  const query = useSlice('ui.chat_room_suggest', (s) => s?.query ?? '');
  const searching = useSlice('ui.chat_room_suggest', (s) => s?.searching ?? false);
  const results = useSlice('ui.chat_room_suggest', (s) => s?.results);
  const timerRef = useRef<number | null>(null);
  const [request] = useState(latestRequest);
  const [draft, setDraft] = useState(query);
  const [failed, setFailed] = useState(false);
  const ready = Array.from(draft.trim()).length >= 2;
  const waiting = ready && !failed && (draft !== query || searching);
  const tracks = ready && !waiting && !failed ? (results ?? []) : [];

  useEffect(() => {
    return () => {
      request.invalidate();
      if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    };
  }, [request]);

  const onChange = (value: string) => {
    setDraft(value);
    setFailed(false);
    request.invalidate();
    if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    timerRef.current = window.setTimeout(() => {
      const current = request.start();
      void rpc('ui.chat_room_suggest_query', { query: value }).catch(() => {
        if (current()) setFailed(true);
      });
    }, 220);
  };

  return (
    <div className="ch-rm-sug-box">
      <label className="ch-rm-sug-field">
        <SearchIcon size={14} />
        <input
          autoFocus
          value={draft}
          onChange={(e) => onChange(e.target.value)}
          placeholder={t('chRmSuggestSearch')}
          className="ch-rm-sug-input"
        />
        {waiting && <LoaderIcon size={13} className="ch-bg-spin" />}
      </label>
      <div className="ch-rm-sug-list">
        {tracks.map((track: RoomSuggestTrackView) => {
          const cover = imageProxyUrl(track.cover_raw, 't200x200');
          return (
            <button
              key={track.urn}
              type="button"
              onClick={() =>
                void rpc('ui.chat_room_suggest_pick', { urn: track.urn }).catch(() => {})
              }
              className="ch-rm-sug-row"
            >
              <span className="ch-rm-sug-row__art">
                <SuggestThumb src={cover} />
              </span>
              <span className="ch-rm-sug-row__meta">
                <span className="ch-rm-sug-row__title">{track.title}</span>
                {track.artist && <span className="ch-rm-sug-row__artist">{track.artist}</span>}
              </span>
            </button>
          );
        })}
        {ready && !waiting && tracks.length === 0 && (
          <p className="ch-rm-sug-empty">{t('chRmSuggestEmpty')}</p>
        )}
      </div>
    </div>
  );
});

const SuggestButtonInner = memo(function SuggestButtonInner({
  disabled,
  direct,
}: {
  disabled: boolean;
  direct: boolean;
}) {
  const t = useT();
  const open = useSlice('ui.chat_room_suggest', (s) => s?.open ?? false);
  const wait = useSlice('ui.chat_room_suggest', (s) => s?.wait_s ?? 0);

  const label =
    wait > 0
      ? t('chRmSuggestWait', { value: wait })
      : t(direct ? 'chRmSuggestAdd' : 'chRmSuggestButton');

  const setOpen = (next: boolean) => {
    void rpc(next ? 'ui.chat_room_suggest_open' : 'ui.chat_room_suggest_close').catch(() => {});
  };

  return (
    <RoomPopover
      open={open}
      onOpenChange={setOpen}
      width={300}
      trigger={
        <button
          type="button"
          data-ui="room-suggest"
          title={label}
          aria-label={label}
          disabled={disabled || wait > 0}
          onClick={() => setOpen(!open)}
          className="ch-rm-sug-btn"
        >
          <span className="ch-rm-sug-btn__ring">
            {wait > 0 ? (
              <span className="ch-rm-sug-btn__wait">{wait}</span>
            ) : (
              <ListPlusIcon size={15} />
            )}
          </span>
          <span className="ch-rm-sug-btn__lbl">
            {t(direct ? 'chRmSuggestAddShort' : 'chRmSuggestShort')}
          </span>
        </button>
      }
    >
      <SuggestSearch />
    </RoomPopover>
  );
});

export const SuggestButton = memo(function SuggestButton(props: {
  disabled: boolean;
  direct: boolean;
}) {
  return (
    <ProfileScope id="chat-room-suggest">
      <SuggestButtonInner {...props} />
    </ProfileScope>
  );
});
