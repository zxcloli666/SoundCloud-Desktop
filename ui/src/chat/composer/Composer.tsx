import type { ChangeEvent, ClipboardEvent, KeyboardEvent } from 'react';
import { memo, useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { focusIfDockComposer } from '../dockFocus';
import { AttachButton } from '../media/AttachButton';
import { handleComposerImagePaste } from '../media/pasteImages';
import { ComposerMediaTray } from '../media/StagedAlbum';
import { EmojiButton, NewcomerRing, NowPlayingButton, SendButton } from './ComposerControls';
import { ComposerGate, isHardGate } from './ComposerGate';
import { ComposerContext, ComposerEmbeds, MentionPopup } from './ComposerParts';
import { composeDisplayEqual, findLastEditableMine, syncHeight } from './composeHelpers';

const ComposerInner = memo(function ComposerInner({
  convId,
  isPublic,
}: {
  convId: string;
  isPublic: boolean;
}) {
  const t = useT();
  const compose = useSlice(`chat_compose:${convId}`, (c) => c, composeDisplayEqual);
  const slowLeftS = useSlice('ui.chat_thread_clock', (c) =>
    isPublic ? (c?.public_slow_left_s ?? 0) : 0,
  );
  const slowTotalS = useSlice('ui.chat_thread_clock', (c) =>
    isPublic ? (c?.public_slow_total_s ?? 0) : 0,
  );

  const areaRef = useRef<HTMLTextAreaElement | null>(null);
  const composingRef = useRef(false);
  const lastRevRef = useRef(-1);
  const mentionKey = `${compose?.mention?.query ?? ''}:${compose?.mention?.candidates.length ?? 0}`;
  const [mentionState, setMentionState] = useState({ key: '', idx: 0 });
  const mentionIdx = mentionState.key === mentionKey ? mentionState.idx : 0;

  const rev = compose?.rev;
  const composeText = compose?.text;
  const composeCaret = compose?.caret;
  const gated = isHardGate(compose?.hint ?? null);

  useLayoutEffect(() => {
    if (gated) {
      lastRevRef.current = -1;
      return;
    }
    const el = areaRef.current;
    if (!el || rev === undefined || composeText === undefined || composeCaret === undefined) return;
    if (rev === lastRevRef.current) return;
    const initial = lastRevRef.current === -1;
    lastRevRef.current = rev;
    if (el.value !== composeText) {
      el.value = composeText;
    }
    syncHeight(el);
    if (!initial && document.activeElement === el) {
      const pos = Math.min(composeCaret, composeText.length);
      el.setSelectionRange(pos, pos);
    }
  }, [rev, composeText, composeCaret, gated]);

  useEffect(() => {
    if (gated || !convId) return;
    focusIfDockComposer(areaRef.current);
  }, [convId, gated]);

  const onChange = useCallback(
    (e: ChangeEvent<HTMLTextAreaElement>) => {
      const el = e.currentTarget;
      syncHeight(el);
      void rpc('chat.compose_text', {
        conv: convId,
        text: el.value,
        caret: el.selectionStart ?? el.value.length,
      }).catch(() => {});
    },
    [convId],
  );

  const onSelect = useCallback(() => {
    const el = areaRef.current;
    if (!el || !compose?.mention) return;
    void rpc('chat.compose_text', {
      conv: convId,
      text: el.value,
      caret: el.selectionStart ?? el.value.length,
    }).catch(() => {});
  }, [convId, compose?.mention]);

  const send = useCallback(() => {
    void rpc('chat.compose_send', { conv: convId }).catch(() => {});
  }, [convId]);

  const cancel = useCallback(() => {
    void rpc('chat.compose_reply', { conv: convId, client_id: null }).catch(() => {});
  }, [convId]);

  const pickMention = useCallback(
    (userId: string) => {
      void rpc('chat.compose_pick_mention', { conv: convId, user_id: userId }).catch(() => {});
      areaRef.current?.focus();
    },
    [convId],
  );

  const wrapSelection = useCallback(
    (marker: string) => {
      const el = areaRef.current;
      if (!el) return;
      const cur = el.value;
      const start = el.selectionStart ?? 0;
      const end = el.selectionEnd ?? start;
      const before = cur.slice(0, start);
      const selected = cur.slice(start, end);
      const after = cur.slice(end);
      const next = `${before}${marker}${selected}${marker}${after}`;
      const caret = end + marker.length * (selected ? 2 : 1);
      el.value = next;
      el.setSelectionRange(caret, caret);
      syncHeight(el);
      void rpc('chat.compose_text', { conv: convId, text: next, caret }).catch(() => {});
    },
    [convId],
  );

  const onKeyDown = useCallback(
    (e: KeyboardEvent<HTMLTextAreaElement>) => {
      if (composingRef.current || e.nativeEvent.isComposing) return;
      const candidates = compose?.mention?.candidates ?? [];
      if (candidates.length > 0) {
        if (e.key === 'ArrowDown') {
          e.preventDefault();
          setMentionState({ key: mentionKey, idx: (mentionIdx + 1) % candidates.length });
          return;
        }
        if (e.key === 'ArrowUp') {
          e.preventDefault();
          setMentionState({
            key: mentionKey,
            idx: (mentionIdx - 1 + candidates.length) % candidates.length,
          });
          return;
        }
        if (e.key === 'Enter' || e.key === 'Tab') {
          e.preventDefault();
          const chosen = candidates[mentionIdx % candidates.length];
          if (chosen) pickMention(chosen.id);
          return;
        }
      }
      if ((e.metaKey || e.ctrlKey) && !e.altKey) {
        const lower = e.key.toLowerCase();
        if (lower === 'b') {
          e.preventDefault();
          wrapSelection('**');
          return;
        }
        if (lower === 'i') {
          e.preventDefault();
          wrapSelection('*');
          return;
        }
      }
      if (
        e.key === 'ArrowUp' &&
        (areaRef.current?.value.length ?? 0) === 0 &&
        compose?.mode === 'new'
      ) {
        const target = findLastEditableMine(convId);
        if (target) {
          e.preventDefault();
          void rpc('chat.compose_edit', { conv: convId, client_id: target }).catch(() => {});
        }
        return;
      }
      if (e.key === 'Escape' && compose) {
        if (compose.mode !== 'new') {
          e.preventDefault();
          e.stopPropagation();
          cancel();
          return;
        }
        if (compose.album) {
          e.preventDefault();
          e.stopPropagation();
          void rpc('ui.chat_album_cancel_start', { conv: convId }).catch(() => {});
          return;
        }
      }
      if (e.key === 'Enter' && !e.shiftKey) {
        e.preventDefault();
        if (compose?.can_send) send();
      }
    },
    [compose, mentionIdx, mentionKey, pickMention, wrapSelection, convId, cancel, send],
  );

  const onPaste = useCallback(
    (e: ClipboardEvent<HTMLTextAreaElement>) => {
      if (!compose || compose.mode === 'edit') return;
      if (
        handleComposerImagePaste(convId, compose.attach_gate, compose.room_host, e.clipboardData)
      ) {
        e.preventDefault();
      }
    },
    [compose, convId],
  );

  if (!compose) return null;
  if (gated) {
    return <ComposerGate hint={compose.hint!} />;
  }

  return (
    <div data-ui="chat-composer" className="ch-comp">
      {compose.mention && (
        <MentionPopup mention={compose.mention} activeIdx={mentionIdx} onPick={pickMention} />
      )}
      <ComposerContext
        convId={convId}
        mode={compose.mode}
        targetId={compose.target}
        onCancel={cancel}
      />
      {compose.mode !== 'edit' && (
        <>
          <ComposerMediaTray
            convId={convId}
            preparing={compose.preparing}
            attachMax={compose.attach_max}
            attachFull={compose.attach_full}
          />
          <ComposerEmbeds
            convId={convId}
            attached={compose.attached_embeds}
            links={compose.links}
          />
        </>
      )}
      <div className="ch-comp__bar">
        {compose.mode !== 'edit' && (
          <AttachButton
            convId={convId}
            gate={compose.attach_gate}
            full={compose.attach_full}
            roomHost={compose.room_host}
            disabled={compose.sending}
          />
        )}
        <textarea
          ref={areaRef}
          rows={1}
          defaultValue={compose.text}
          onChange={onChange}
          onSelect={onSelect}
          onKeyDown={onKeyDown}
          onPaste={onPaste}
          onCompositionStart={() => {
            composingRef.current = true;
          }}
          onCompositionEnd={() => {
            composingRef.current = false;
          }}
          placeholder={t('chThCompPlaceholder')}
          aria-label={t('chThCompPlaceholder')}
          data-ui="chat-composer-input"
          className="ch-comp__input"
        />
        <div className="ch-comp__tools">
          {compose.newcomer_max !== null && compose.newcomer_bytes !== null && (
            <NewcomerRing
              used={compose.newcomer_bytes}
              max={compose.newcomer_max}
              over={compose.newcomer_over}
            />
          )}
          {compose.show_counter && (
            <span className={compose.over_max ? 'ch-comp__count is-over' : 'ch-comp__count'}>
              {compose.text_max - compose.rich_len}
            </span>
          )}
          {compose.mode !== 'edit' && (
            <NowPlayingButton convId={convId} disabled={compose.sending} />
          )}
          <EmojiButton onFocusInput={() => areaRef.current?.focus()} />
          <SendButton
            mode={compose.mode}
            canSend={compose.can_send}
            sending={compose.sending}
            slowLeftS={slowLeftS}
            slowTotalS={slowTotalS}
            onSend={send}
          />
        </div>
      </div>
    </div>
  );
});

export const Composer = memo(function Composer(props: { convId: string; isPublic: boolean }) {
  return (
    <ProfileScope id="chat-composer">
      <ComposerInner key={props.convId} {...props} />
    </ProfileScope>
  );
});
