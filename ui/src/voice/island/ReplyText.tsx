import { memo, useLayoutEffect, useRef } from 'react';
import { useSlice } from '../../core';
import type { VoiceReplyUiView } from '../../core/gen/rpc';
import { Dots } from './parts';

const EMPTY_CHUNKS: string[] = [];

type ReplySlice = { chunks: string[]; text: string };
const EMPTY_REPLY: ReplySlice = { chunks: EMPTY_CHUNKS, text: '' };

function selectReply(r: VoiceReplyUiView | undefined): ReplySlice {
  if (!r) return EMPTY_REPLY;
  return { chunks: r.chunks, text: r.text };
}

function sameReply(a: ReplySlice, b: ReplySlice): boolean {
  if (a === b) return true;
  if (a.text !== b.text || a.chunks.length !== b.chunks.length) return false;
  for (let i = 0; i < a.chunks.length; i++) {
    if (a.chunks[i] !== b.chunks[i]) return false;
  }
  return true;
}

export const ReplyText = memo(function ReplyText({ live }: { live: boolean }) {
  const { chunks, text } = useSlice('ui.voice_reply', selectReply, sameReply);
  const boxRef = useRef<HTMLDivElement>(null);

  const hasText = live ? chunks.length > 0 || text.length > 0 : text.length > 0;
  const scrollSig = live ? chunks.length + text.length : 0;

  useLayoutEffect(() => {
    const el = boxRef.current;
    if (!el || !live || scrollSig === 0) return;
    el.scrollTop = el.scrollHeight;
    el.classList.toggle('is-masked', el.scrollTop > 1);
  }, [scrollSig, live]);

  if (!hasText) {
    return live ? (
      <div data-ui="voice-reply" className="vx-reply">
        <Dots />
      </div>
    ) : null;
  }

  return (
    <div
      ref={boxRef}
      data-ui="voice-reply"
      className="vx-reply"
      onScroll={(e) => e.currentTarget.classList.toggle('is-masked', e.currentTarget.scrollTop > 1)}
    >
      {live && chunks.length > 0
        ? chunks.map((chunk, i) => (
            <span key={i} className="vx-reply__chunk">
              {chunk}
            </span>
          ))
        : text}
    </div>
  );
});
