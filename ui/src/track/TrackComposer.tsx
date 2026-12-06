import { memo, useCallback, useEffect, useLayoutEffect, useRef } from 'react';
import { rpc, useSlice } from '../core';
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
  const isCurrent = useSlice('ui.track_play', (p) => p?.isCurrent ?? false);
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
    let raf = 0;
    let lastSec = -1;
    const paint = () => {
      if (document.visibilityState !== 'hidden') {
        const clock = store.get('player.clock') as PlayerClock | undefined;
        const sec = Math.max(0, Math.floor(extrapolatePosition(clock, 0)));
        if (sec !== lastSec && momentRef.current) {
          momentRef.current.textContent = formatTime(sec);
          lastSec = sec;
        }
      }
      raf = requestAnimationFrame(paint);
    };
    raf = requestAnimationFrame(paint);
    return () => cancelAnimationFrame(raf);
  }, [isCurrent]);

  const submit = useCallback(() => {
    const text = inputRef.current?.value.trim() ?? '';
    if (!text || postingRef.current || inFlightRef.current) return;
    inFlightRef.current = true;
    syncSendButton();
    void rpc('ui.track_post_comment', { body: text, atPlayback: isCurrent })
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
