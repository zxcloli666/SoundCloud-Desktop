import { memo, useEffect, useRef, useState } from 'react';
import { rpc, usePageVisible, useSlice } from '../../core';
import type { ComposeMode } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { CheckIcon, DiscIcon, ImagePlusIcon, SendIcon } from '../../ui';
import { osEmojiShortcut, tPlural } from '../threadFormat';
import { SmileIcon } from '../threadIcons';

export const EmojiButton = memo(function EmojiButton({
  onFocusInput,
}: {
  onFocusInput: () => void;
}) {
  const t = useT();
  const os = useSlice('ui.chat_shell', (s) => s?.os);
  const [hintOpen, setHintOpen] = useState(false);
  const timerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    };
  }, []);

  const onClick = () => {
    onFocusInput();
    setHintOpen(true);
    if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    timerRef.current = window.setTimeout(() => setHintOpen(false), 2600);
  };

  return (
    <div className="ch-comp__emoji-wrap">
      {hintOpen && (
        <div role="status" className="ch-comp__emoji-hint">
          {t('chThCompEmojiHint', { keys: osEmojiShortcut(os) })}
        </div>
      )}
      <button
        type="button"
        title={t('chThCompEmoji')}
        aria-label={t('chThCompEmoji')}
        onClick={onClick}
        className="ch-icon-round"
      >
        <SmileIcon size={17} />
      </button>
    </div>
  );
});

export const NowPlayingButton = memo(function NowPlayingButton({
  convId,
  disabled,
}: {
  convId: string;
  disabled: boolean;
}) {
  const t = useT();
  const visible = usePageVisible();
  const trackTitle = useSlice('ui.player_track', (tr) => (tr?.urn ? tr.title : null));
  const playing = useSlice('player.now', (n) => Boolean(n?.playing));
  const label = trackTitle
    ? t('chThCompNowPlaying', { title: trackTitle })
    : t('chThCompNothingPlaying');

  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      disabled={disabled || !trackTitle}
      onClick={() => void rpc('ui.chat_compose_now_playing', { conv: convId }).catch(() => {})}
      className={
        playing && visible ? 'ch-icon-round ch-comp__np is-spinning' : 'ch-icon-round ch-comp__np'
      }
    >
      <DiscIcon size={16} />
    </button>
  );
});

export const NewcomerRing = memo(function NewcomerRing({
  used,
  max,
}: {
  used: number;
  max: number;
}) {
  const t = useT();
  const lang = useLang();
  const ratio = max > 0 ? Math.min(1, used / max) : 0;
  const over = used > max;
  const left = Math.max(0, max - used);
  const r = 9;
  const c = 2 * Math.PI * r;
  const title = over
    ? t('chPubNewcomerOver')
    : tPlural(
        t,
        lang,
        left,
        'chPubNewcomerLeftOne',
        'chPubNewcomerLeftFew',
        'chPubNewcomerLeftOther',
      );

  return (
    <span title={title} className={over ? 'ch-ring is-over' : 'ch-ring'}>
      <svg width="24" height="24" viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="12" cy="12" r={r} className="ch-ring__track" />
        <circle
          cx="12"
          cy="12"
          r={r}
          className="ch-ring__fill"
          strokeDasharray={c}
          strokeDashoffset={c * (1 - ratio)}
        />
      </svg>
    </span>
  );
});

export const SendButton = memo(function SendButton({
  mode,
  canSend,
  sending,
  slowLeftS,
  slowTotalS,
  onSend,
}: {
  mode: ComposeMode;
  canSend: boolean;
  sending: boolean;
  slowLeftS: number;
  slowTotalS: number;
  onSend: () => void;
}) {
  const t = useT();
  const lang = useLang();
  if (mode !== 'edit' && slowLeftS > 0) {
    const r = 13;
    const c = 2 * Math.PI * r;
    const ratio = slowTotalS > 0 ? Math.min(1, slowLeftS / slowTotalS) : 1;
    const title = tPlural(
      t,
      lang,
      slowLeftS,
      'chPubSlowWaitOne',
      'chPubSlowWaitFew',
      'chPubSlowWaitOther',
    );
    return (
      <span title={title} data-ui="chat-slow-ring" className="ch-slow-ring">
        <svg width="32" height="32" viewBox="0 0 32 32" aria-hidden="true">
          <circle cx="16" cy="16" r={r} className="ch-ring__track" />
          <circle
            cx="16"
            cy="16"
            r={r}
            className="ch-ring__fill"
            strokeDasharray={c}
            strokeDashoffset={c * (1 - ratio)}
          />
        </svg>
        <span className="ch-slow-ring__n">{slowLeftS}</span>
      </span>
    );
  }

  return (
    <button
      type="button"
      data-ui="chat-send-btn"
      title={mode === 'edit' ? t('chThCompSave') : t('chThCompSend')}
      aria-label={mode === 'edit' ? t('chThCompSave') : t('chThCompSend')}
      disabled={!canSend || sending}
      onClick={onSend}
      className={canSend ? 'ch-comp__send is-ready' : 'ch-comp__send'}
    >
      {mode === 'edit' ? <CheckIcon size={16} /> : <SendIcon size={15} />}
    </button>
  );
});

export const MediaComposeSlot = memo(function MediaComposeSlot({ convId }: { convId: string }) {
  const t = useT();
  return (
    <button
      type="button"
      data-ui="chat-media-attach-slot"
      data-conv={convId}
      title={t('chSlotMediaAttachTitle')}
      aria-label={t('chSlotMediaAttachTitle')}
      disabled
      className="ch-icon-round ch-comp__slot-btn"
    >
      <ImagePlusIcon size={16} />
    </button>
  );
});
