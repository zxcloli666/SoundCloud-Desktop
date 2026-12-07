import {
  type ChangeEvent,
  type KeyboardEvent,
  memo,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatMsg, ChatThread } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import * as store from '../../core/store';
import { useT } from '../../i18n';
import {
  EmojiButton,
  MediaComposeSlot,
  NewcomerRing,
  NowPlayingButton,
  SendButton,
} from './ComposerControls';
import { ComposerGate, isHardGate } from './ComposerGate';
import { ComposerContext, ComposerEmbeds, MentionPopup } from './ComposerParts';

const MAX_HEIGHT = 156;

function findLastEditableMine(convId: string): string | null {
  const thread = store.get(`chat_thread:${convId}`) as ChatThread | undefined;
  if (!thread) return null;
  for (let i = thread.rows.length - 1; i >= 0; i -= 1) {
    const row = thread.rows[i];
    if (!row?.startsWith('msg:')) continue;
    const cid = row.slice(4);
    const msg = store.get(`chat_msg:${convId}:${cid}`) as ChatMsg | undefined;
    if (msg?.mine && msg.kind === 'text' && msg.seq !== null) {
      return cid;
    }
  }
  return null;
}

const ComposerInner = memo(function ComposerInner({
  convId,
  isPublic,
}: {
  convId: string;
  isPublic: boolean;
}) {
  const t = useT();
  const compose = useSlice(`chat_compose:${convId}`, (c) => c);
  const slowLeftS = useSlice('ui.chat_thread_clock', (c) =>
    isPublic ? (c?.publicSlowLeftS ?? 0) : 0,
  );
  const slowTotalS = useSlice('ui.chat_thread_clock', (c) =>
    isPublic ? (c?.publicSlowTotalS ?? 0) : 0,
  );

  const areaRef = useRef<HTMLTextAreaElement | null>(null);
  const composingRef = useRef(false);
  const lastRevRef = useRef(-1);
  const [draft, setDraft] = useState(compose?.text ?? '');
  const mentionKey = `${compose?.mention?.query ?? ''}:${compose?.mention?.candidates.length ?? 0}`;
  const [mentionState, setMentionState] = useState({ key: '', idx: 0 });
  const mentionIdx = mentionState.key === mentionKey ? mentionState.idx : 0;

  const rev = compose?.rev;
  const composeText = compose?.text;
  const composeCaret = compose?.caret;

  useEffect(() => {
    if (rev === undefined || composeText === undefined || composeCaret === undefined) return;
    if (rev !== lastRevRef.current) {
      lastRevRef.current = rev;
      setDraft(composeText);
      const el = areaRef.current;
      if (el) {
        const pos = Math.min(composeCaret, composeText.length);
        requestAnimationFrame(() => {
          if (document.activeElement === el) {
            el.setSelectionRange(pos, pos);
          }
        });
      }
    }
  }, [rev, composeText, composeCaret]);

  useLayoutEffect(() => {
    const el = areaRef.current;
    if (!el) return;
    el.style.height = '0px';
    const next = draft.length > 0 ? Math.min(MAX_HEIGHT, Math.max(24, el.scrollHeight)) : 24;
    el.style.height = `${next}px`;
  }, [draft]);

  const pushText = useCallback(
    (text: string, caret: number) => {
      setDraft(text);
      void rpc('chat.compose_text', { conv: convId, text, caret }).catch(() => {});
    },
    [convId],
  );

  const onChange = useCallback(
    (e: ChangeEvent<HTMLTextAreaElement>) => {
      pushText(e.target.value, e.target.selectionStart ?? e.target.value.length);
    },
    [pushText],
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
    void rpc('chat.compose_reply', { conv: convId, clientId: null }).catch(() => {});
  }, [convId]);

  const pickMention = useCallback(
    (userId: string) => {
      void rpc('chat.compose_pick_mention', { conv: convId, userId }).catch(() => {});
      areaRef.current?.focus();
    },
    [convId],
  );

  const wrapSelection = useCallback(
    (marker: string) => {
      const el = areaRef.current;
      if (!el) return;
      const start = el.selectionStart ?? 0;
      const end = el.selectionEnd ?? start;
      const before = draft.slice(0, start);
      const selected = draft.slice(start, end);
      const after = draft.slice(end);
      const next = `${before}${marker}${selected}${marker}${after}`;
      const caret = end + marker.length * (selected ? 2 : 1);
      pushText(next, caret);
    },
    [draft, pushText],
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
      if (e.key === 'ArrowUp' && draft.length === 0 && compose?.mode === 'new') {
        const target = findLastEditableMine(convId);
        if (target) {
          e.preventDefault();
          void rpc('chat.compose_edit', { conv: convId, clientId: target }).catch(() => {});
        }
        return;
      }
      if (e.key === 'Escape' && compose && compose.mode !== 'new') {
        e.preventDefault();
        e.stopPropagation();
        cancel();
        return;
      }
      if (e.key === 'Enter' && !e.shiftKey) {
        e.preventDefault();
        if (compose?.canSend) send();
      }
    },
    [
      compose,
      mentionIdx,
      mentionKey,
      pickMention,
      wrapSelection,
      draft.length,
      convId,
      cancel,
      send,
    ],
  );

  if (!compose) return null;
  if (isHardGate(compose.hint)) {
    return <ComposerGate hint={compose.hint!} />;
  }

  const showCounter = compose.textMax > 0 && compose.richLen >= Math.floor(compose.textMax * 0.85);
  const overMax = compose.richLen > compose.textMax;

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
        <ComposerEmbeds convId={convId} attached={compose.attachedEmbeds} links={compose.links} />
      )}
      <div className="ch-comp__bar">
        {compose.mode !== 'edit' && <MediaComposeSlot convId={convId} />}
        <textarea
          ref={areaRef}
          rows={1}
          value={draft}
          onChange={onChange}
          onSelect={onSelect}
          onKeyDown={onKeyDown}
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
          {compose.newcomerMax !== null && compose.newcomerBytes !== null && (
            <NewcomerRing used={compose.newcomerBytes} max={compose.newcomerMax} />
          )}
          {showCounter && (
            <span className={overMax ? 'ch-comp__count is-over' : 'ch-comp__count'}>
              {compose.textMax - compose.richLen}
            </span>
          )}
          {compose.mode !== 'edit' && (
            <NowPlayingButton convId={convId} disabled={compose.sending} />
          )}
          <EmojiButton onFocusInput={() => areaRef.current?.focus()} />
          <SendButton
            mode={compose.mode}
            canSend={compose.canSend}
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
      <ComposerInner {...props} />
    </ProfileScope>
  );
});
