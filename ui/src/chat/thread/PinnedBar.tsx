import { memo, useEffect, useMemo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatMsg, ChatThread } from '../../core/gen/rpc';
import * as store from '../../core/store';
import { useT } from '../../i18n';
import { CloseIcon, PinIcon } from '../../ui';

function findPinnedClientId(convId: string, seq: number): string | null {
  const thread = store.get(`chat_thread:${convId}`) as ChatThread | undefined;
  const rows = thread?.rows ?? [];
  for (let i = rows.length - 1; i >= 0; i -= 1) {
    const row = rows[i];
    if (!row?.startsWith('msg:')) continue;
    const cid = row.slice(4);
    const msg = store.get(`chat_msg:${convId}:${cid}`) as ChatMsg | undefined;
    if (msg?.seq === seq) return cid;
  }
  return null;
}

export const PinnedBar = memo(function PinnedBar({
  convId,
  onJump,
}: {
  convId: string;
  onJump: (seq: number) => void;
}) {
  const t = useT();
  const [cursor, setCursor] = useState(0);
  const pinsKey = useSlice(`chat_thread:${convId}`, (th) => (th ? th.pins.join(',') : ''));
  const canPin = useSlice(`chat_thread:${convId}`, (th) => Boolean(th?.can_pin));

  const ordered = useMemo(
    () =>
      pinsKey
        ? pinsKey
            .split(',')
            .map((v) => Number(v))
            .filter((n) => Number.isFinite(n))
            .sort((a, b) => b - a)
        : [],
    [pinsKey],
  );
  const total = ordered.length;
  const activeIdx = total > 0 ? cursor % total : 0;
  const activeSeq = ordered[activeIdx];

  const [resolved, setResolved] = useState<{ key: string; id: string | null }>({
    key: '',
    id: null,
  });
  const resolveKey = `${convId}:${activeSeq ?? ''}`;
  const immediateId = activeSeq !== undefined ? findPinnedClientId(convId, activeSeq) : null;
  const clientId = immediateId ?? (resolved.key === resolveKey ? resolved.id : null);

  useEffect(() => {
    if (activeSeq === undefined || immediateId) return;
    const thread = store.get(`chat_thread:${convId}`) as ChatThread | undefined;
    const rows = thread?.rows ?? [];
    const unsubs: Array<() => void> = [];
    const check = () => {
      const found = findPinnedClientId(convId, activeSeq);
      if (found) {
        setResolved({ key: resolveKey, id: found });
        for (const u of unsubs) u();
        unsubs.length = 0;
      }
    };
    const start = Math.max(0, rows.length - 60);
    for (let i = rows.length - 1; i >= start; i -= 1) {
      const row = rows[i];
      if (!row?.startsWith('msg:')) continue;
      unsubs.push(store.listen(`chat_msg:${convId}:${row.slice(4)}`, check));
    }
    check();
    return () => {
      for (const u of unsubs) u();
    };
  }, [convId, activeSeq, immediateId, resolveKey]);

  const msg = useSlice(clientId ? `chat_msg:${convId}:${clientId}` : 'chat_msg:', (m) =>
    clientId ? m : undefined,
  );

  if (activeSeq === undefined) return null;

  const preview =
    msg?.parts
      .map((p) => p.text)
      .join('')
      .trim() ||
    msg?.embeds[0]?.title?.trim() ||
    (msg?.media.length ? t('chPrevImage') : t('chThPinnedUnloaded'));

  const segCount = Math.min(total, 4);
  const activeSeg = total <= 4 ? activeIdx : Math.floor((activeIdx / total) * segCount);

  const handleClick = () => {
    onJump(activeSeq);
    if (total > 1) {
      setCursor((c) => (c + 1) % total);
    }
  };

  const handleUnpin = () => {
    if (!clientId) return;
    void rpc('ui.chat_msg_pin', {
      conv: convId,
      client_id: clientId,
      pinned: false,
    }).catch(() => {});
  };

  return (
    <div data-ui="chat-pinned-bar" className="ch-pinbar">
      <button type="button" onClick={handleClick} className="ch-pinbar__body">
        <span aria-hidden="true" className="ch-pinbar__track">
          {Array.from({ length: segCount }, (_, i) => (
            <span
              key={i}
              className={i === activeSeg ? 'ch-pinbar__seg is-active' : 'ch-pinbar__seg'}
            />
          ))}
        </span>
        <span className="ch-pinbar__copy">
          <span className="ch-pinbar__label">
            <PinIcon size={11} />
            {total === 1
              ? t('chThPinnedOne')
              : t('chThPinnedMany', { index: activeIdx + 1, total })}
          </span>
          <span className="ch-pinbar__snippet">{preview}</span>
        </span>
      </button>
      {canPin && clientId && (
        <button
          type="button"
          title={t('chThActUnpin')}
          aria-label={t('chThActUnpin')}
          onClick={handleUnpin}
          className="ch-icon-round ch-pinbar__close"
        >
          <CloseIcon size={13} />
        </button>
      )}
    </div>
  );
});
