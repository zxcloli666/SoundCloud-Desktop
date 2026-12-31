import { memo, useCallback, useEffect, useLayoutEffect, useRef } from 'react';
import { isPageVisible, rpc, startVisibleInterval, useSlice } from '../core';
import type { PlayerClock } from '../core/gen/rpc';
import * as store from '../core/store';
import { useT } from '../i18n';
import { ClockIcon, extrapolatePosition, formatTime, SendIcon } from '../ui';
import './TrackComposer.css';

export const CommentComposer = memo(function CommentComposer({
  urn,
  posting,
}: {
  urn: string;
  posting: boolean;
}) {
  const t = useT();
  const isCurrent = useSlice('ui.track_play', (p) => p?.is_current ?? false);
  const inputRef = useRef<HTMLTextAreaElement | null>(null);
  const sendRef = useRef<HTMLButtonElement | null>(null);
  const momentRef = useRef<HTMLSpanElement | null>(null);
  const inFlightRef = useRef(false);
  const postingRef = useRef(posting);
  postingRef.current = posting;

  const syncSendButton = useCallback(() => {
    const btn = sendRef.current;
    if (!btn) return;
    const hasText = (inputRef.current?.value.trim().length ?? 0) > 0;
    btn.disabled = !hasText || postingRef.current || inFlightRef.current;
    btn.classList.toggle('is-ready', hasText);
  }, []);

  useEffect(() => {
    if (urn && inputRef.current) inputRef.current.value = '';
    inFlightRef.current = false;
    syncSendButton();
  }, [urn, syncSendButton]);

  useLayoutEffect(() => {
    postingRef.current = posting;
    syncSendButton();
  }, [posting, syncSendButton]);

  useEffect(() => {
    if (!isCurrent) return;
    let lastSec = -1;
    const paint = () => {
      const clock = store.get('player.clock') as PlayerClock | undefined;
      const sec = Math.max(0, Math.floor(extrapolatePosition(clock, 0)));
      if (sec !== lastSec && momentRef.current) {
        momentRef.current.textContent = formatTime(sec);
        lastSec = sec;
      }
    };
    if (isPageVisible()) paint();
    return startVisibleInterval(paint, 250, { onShow: paint });
  }, [isCurrent]);

  const submit = useCallback(() => {
    const text = inputRef.current?.value.trim() ?? '';
    if (!text || postingRef.current || inFlightRef.current) return;
    inFlightRef.current = true;
    syncSendButton();
    void rpc('ui.track_post_comment', { body: text, at_playback: isCurrent })
      .then(() => {
        if (inputRef.current) inputRef.current.value = '';
      })
      .catch(() => {})
      .finally(() => {
        inFlightRef.current = false;
        syncSendButton();
      });
  }, [isCurrent, syncSendButton]);

  return (
    <div className="tr-composer">
      {isCurrent && (
        <div className="tr-composer__at">
          <ClockIcon size={10} />
          <span>{t('trCommentAt')}</span>
          <span ref={momentRef} className="tr-composer__time">
            0:00
          </span>
        </div>
      )}
      <div className="tr-composer__row">
        <textarea
          ref={inputRef}
          defaultValue=""
          onChange={syncSendButton}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && !e.shiftKey) {
              e.preventDefault();
              submit();
            }
          }}
          rows={2}
          placeholder={t('trAddComment')}
          className="tr-composer__input"
        />
        <button
          ref={sendRef}
          type="button"
          aria-label={t('trSendComment')}
          onClick={submit}
          className="tr-composer__send"
        >
          <SendIcon size={15} />
        </button>
      </div>
    </div>
  );
});
