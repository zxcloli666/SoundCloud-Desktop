import type { ChatCompose, ChatMsg, ChatThread } from '../../core/gen/rpc';
import * as store from '../../core/store';

const MAX_HEIGHT = 156;
const MIN_HEIGHT = 28;

export function syncHeight(el: HTMLTextAreaElement) {
  el.style.overflowY = 'hidden';
  el.style.height = 'auto';
  const rawHeight = el.scrollHeight;
  const next = Math.min(MAX_HEIGHT, Math.max(MIN_HEIGHT, rawHeight));
  el.style.height = `${next}px`;
  el.style.overflowY = rawHeight > MAX_HEIGHT ? 'auto' : 'hidden';
}

function sameMention(a: ChatCompose['mention'], b: ChatCompose['mention']): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  if (a.query !== b.query || a.start !== b.start) return false;
  if (a.candidates.length !== b.candidates.length) return false;
  for (let i = 0; i < a.candidates.length; i += 1) {
    if (a.candidates[i]?.id !== b.candidates[i]?.id) return false;
  }
  return true;
}

function sameLinks(a: ChatCompose['links'], b: ChatCompose['links']): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i += 1) {
    if (a[i]?.url !== b[i]?.url || a[i]?.embed?.urn !== b[i]?.embed?.urn) return false;
  }
  return true;
}

function sameEmbeds(a: ChatCompose['attached_embeds'], b: ChatCompose['attached_embeds']): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i += 1) {
    if (a[i]?.urn !== b[i]?.urn) return false;
  }
  return true;
}

function sameStrings(a: readonly string[], b: readonly string[]): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i += 1) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

export function composeDisplayEqual(
  a: ChatCompose | undefined,
  b: ChatCompose | undefined,
): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.rev === b.rev &&
    a.mode === b.mode &&
    a.target === b.target &&
    a.can_send === b.can_send &&
    a.hint === b.hint &&
    a.sending === b.sending &&
    a.show_counter === b.show_counter &&
    a.over_max === b.over_max &&
    a.text_max === b.text_max &&
    (!a.show_counter || a.rich_len === b.rich_len) &&
    a.newcomer_bytes === b.newcomer_bytes &&
    a.newcomer_max === b.newcomer_max &&
    a.newcomer_over === b.newcomer_over &&
    sameMention(a.mention, b.mention) &&
    sameLinks(a.links, b.links) &&
    sameEmbeds(a.attached_embeds, b.attached_embeds) &&
    sameStrings(a.attachments, b.attachments) &&
    a.album === b.album &&
    a.preparing === b.preparing &&
    a.attach_gate === b.attach_gate &&
    a.attach_max === b.attach_max &&
    a.attach_left === b.attach_left &&
    a.attach_full === b.attach_full &&
    a.room_host === b.room_host
  );
}

export function findLastEditableMine(convId: string): string | null {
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
