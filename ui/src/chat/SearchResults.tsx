import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { ChatHit } from '../core/gen/rpc';
import { useLang, useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import { VirtualList } from '../ui';
import { ConversationAvatar } from './ConversationAvatar';
import { convTitle, formatRowTime } from './format';
import { ListEmpty, ListFailed, ListSkeleton } from './ListEmpty';

const EMPTY_HITS: ReadonlyArray<ChatHit> = [];
const HIT_ROW_HEIGHT = 64;

const HitRow = memo(function HitRow({
  hit,
  onOpen,
}: {
  hit: ChatHit;
  onOpen: (convId: string) => void;
}) {
  const t = useT();
  const lang = useLang();
  const conv = useSlice(`chat_conv:${hit.conv}`, (c) => c);
  const rowTime = useSlice(`ui_chat_time:hit:${hit.conv}:${hit.seq}`, (tm) => tm);
  const title = convTitle(conv, t);
  const snippet = hit.snippet.map((seg) => seg.text).join('');

  return (
    <button
      type="button"
      onClick={() => onOpen(hit.conv)}
      className="ch-row"
      style={{
        width: 'calc(100% - 16px)',
        border: 0,
        background: 'transparent',
        textAlign: 'left',
      }}
    >
      <ConversationAvatar
        id={hit.conv}
        kind={conv?.kind ?? 'direct'}
        src={conv?.avatar ?? null}
        name={title}
        size={36}
      />
      <span className="ch-row__body">
        <span className="ch-row__top">
          <span className="ch-row__title">
            {conv?.kind === 'direct' && conv.peer ? (
              <StyledNick userId={conv.peer} name={title} compact />
            ) : (
              title
            )}
          </span>
          <span className="ch-row__time">{formatRowTime(rowTime, lang)}</span>
        </span>
        <span className="ch-row__bot">
          <span className="ch-row__trunc">{snippet}</span>
        </span>
      </span>
    </button>
  );
});

export const SearchResults = memo(function SearchResults({
  onOpen,
}: {
  onOpen: (convId: string) => void;
}) {
  const query = useSlice('chat.search', (s) => s?.query ?? '');
  const state = useSlice('chat.search', (s) => s?.state ?? 'idle');
  const hits = useSlice('chat.search', (s) => s?.hits ?? EMPTY_HITS);
  const more = useSlice('chat.search', (s) => s?.more ?? false);

  const onNearEnd = useCallback(() => {
    if (more && state !== 'searching') {
      void rpc('chat.search_more').catch(() => {});
    }
  }, [more, state]);

  const getKey = useCallback((hit: ChatHit) => `${hit.conv}:${hit.seq}`, []);
  const renderRow = useCallback((hit: ChatHit) => <HitRow hit={hit} onOpen={onOpen} />, [onOpen]);

  if (state === 'searching' && hits.length === 0) return <ListSkeleton rows={4} />;
  if (state === 'failed') {
    return (
      <ListFailed
        onRetry={() => void rpc('chat.search', { query: query.trim(), conv: null }).catch(() => {})}
      />
    );
  }
  if (hits.length === 0) return <ListEmpty kind="search" />;

  return (
    <VirtualList
      items={hits}
      rowHeight={HIT_ROW_HEIGHT}
      overscan={6}
      getKey={getKey}
      renderRow={renderRow}
      onNearEnd={onNearEnd}
      className="ch-vlist"
    />
  );
});
