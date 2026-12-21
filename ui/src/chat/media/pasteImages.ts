import { rpc, rpcBytes } from '../../core';
import type { ChatAttachGate } from '../../core/gen/rpc';

export async function attachBrowserFiles(
  convId: string,
  files: readonly File[],
  fallbackName: string,
): Promise<void> {
  for (const file of files) {
    try {
      const bytes = await file.arrayBuffer();
      await rpcBytes('chat.attach_data', bytes, {
        'x-chat-conv': convId,
        'x-chat-name': file.name || fallbackName,
      });
    } catch {}
  }
}

export function handleComposerImagePaste(
  convId: string,
  gate: ChatAttachGate,
  roomHost: boolean,
  dt: DataTransfer | null,
): boolean {
  if (!dt) return false;
  const plain = dt.getData('text/plain');
  if (plain && plain.length > 0) return false;
  const files: File[] = [];
  for (let i = 0; i < dt.items.length; i += 1) {
    const item = dt.items[i];
    if (item?.kind === 'file') {
      const f = item.getAsFile();
      if (f) files.push(f);
    }
  }
  if (files.length === 0) return false;
  if (gate !== 'open') {
    if (gate !== 'hidden') {
      void rpc('ui.chat_gate_open', { conv: convId, gate, room_host: roomHost }).catch(() => {});
    }
    return true;
  }
  void attachBrowserFiles(convId, files, 'pasted.png');
  return true;
}
