import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { MusicNoteIcon, RefreshIcon } from '../../ui';
import { EmbedCard } from '../embeds/EmbedCard';

export const TracksTab = memo(function TracksTab({
  convId,
  onJump,
}: {
  convId: string;
  onJump: (seq: number) => void;
}) {
  const t = useT();
  const tab = useSlice(`chat_embeds:${convId}`, (v) => v);

  if (!tab || (tab.loading && tab.items.length === 0)) {
    return (
      <div className="ch-info__tab-body">
        <div className="ch-emb-skel" />
        <div className="ch-emb-skel" />
      </div>
    );
  }

  if (tab.failed && tab.items.length === 0) {
    return (
      <div className="ch-info__empty">
        <p>{t('chThInfoTracksFailed')}</p>
        <button
          type="button"
          onClick={() => void rpc('chat.embeds_open', { conv: convId }).catch(() => {})}
          className="ch-btn ch-btn--ghost"
        >
          <RefreshIcon size={13} />
          <span>{t('chThRetry')}</span>
        </button>
      </div>
    );
  }

  if (tab.items.length === 0) {
    return (
      <div className="ch-info__empty">
        <MusicNoteIcon size={20} />
        <p>{t('chThInfoNoTracks')}</p>
      </div>
    );
  }

  return (
    <div className="ch-info__tab-body">
      {tab.items.map((hit) => (
        <div key={`${hit.seq}:${hit.position}`} className="ch-info__embed-wrap">
          <EmbedCard embed={hit.embed} compact />
          <button type="button" onClick={() => onJump(hit.seq)} className="ch-info__jump-link">
            {t('chEmbOpen')}
          </button>
        </div>
      ))}
      {tab.more && (
        <button
          type="button"
          disabled={tab.loading}
          onClick={() => void rpc('chat.embeds_more', { conv: convId }).catch(() => {})}
          className="ch-btn ch-btn--ghost ch-info__more"
        >
          {t('chPubLogMore')}
        </button>
      )}
    </div>
  );
});
