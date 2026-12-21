import { memo, useCallback, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { TrackCreditItem } from '../core/gen/rpc';
import { type MessageKey, useLang, useT } from '../i18n';
import { navigate } from '../router';
import {
  ChevronDownIcon,
  ChevronUpIcon,
  formatCount,
  formatDateShort,
  formatDurationLong,
  HashIcon,
} from '../ui';
import { RichText } from './RichText';
import './TrackLinerNotes.css';

function creditLabel(kind: TrackCreditItem['kind']): MessageKey {
  switch (kind) {
    case 'album':
      return 'trAlbum';
    case 'released':
      return 'trReleased';
    case 'language':
      return 'trLanguage';
    case 'full_length':
      return 'trFullLength';
    case 'isrc':
      return 'trIsrc';
  }
}

export const TrackLinerNotes = memo(function TrackLinerNotes() {
  const t = useT();
  const lang = useLang();
  const liner = useSlice('ui.track_liner', (v) => v);
  const [expanded, setExpanded] = useState(false);

  const urn = liner?.urn ?? null;
  useEffect(() => {
    if (urn !== null) setExpanded(false);
  }, [urn]);

  const onSeek = useCallback((seconds: number) => {
    void rpc('ui.track_seek', { seconds }).catch(() => {});
  }, []);

  if (!liner?.urn) return null;

  const desc = liner.description?.trim() ?? '';
  const descLong = desc.length > 280;

  return (
    <section className="tr-liner">
      <div className="tr-orbs">
        {liner.plays != null && (
          <div className="tr-orb">
            <span className="tr-orb__val">{formatCount(liner.plays)}</span>
            <span className="tr-orb__lbl">{t('trPlays')}</span>
          </div>
        )}
        {liner.likes != null && (
          <div className="tr-orb">
            <span className="tr-orb__val">{formatCount(liner.likes)}</span>
            <span className="tr-orb__lbl">{t('trLikes')}</span>
          </div>
        )}
        {liner.reposts != null && (
          <div className="tr-orb">
            <span className="tr-orb__val">{formatCount(liner.reposts)}</span>
            <span className="tr-orb__lbl">{t('trReposts')}</span>
          </div>
        )}
        {liner.comments != null && (
          <div className="tr-orb">
            <span className="tr-orb__val">{formatCount(liner.comments)}</span>
            <span className="tr-orb__lbl">{t('trComments')}</span>
          </div>
        )}
      </div>

      {desc && (
        <div className="tr-liner__desc-wrap">
          <h3 className="tr-kicker">{t('trDescription')}</h3>
          <p className={!expanded && descLong ? 'tr-liner__desc is-clamped' : 'tr-liner__desc'}>
            <RichText parts={liner.description_parts} fallback={desc} onSeek={onSeek} />
          </p>
          {descLong && (
            <button type="button" className="tr-liner__more" onClick={() => setExpanded((v) => !v)}>
              {expanded ? <ChevronUpIcon size={13} /> : <ChevronDownIcon size={13} />}
              {expanded ? t('trShowLess') : t('trShowMore')}
            </button>
          )}
        </div>
      )}

      {liner.credits.length > 0 && (
        <div className="tr-credits-grid">
          {liner.credits.map((item) => {
            const display =
              item.kind === 'full_length'
                ? formatDurationLong(Number(item.value) || 0)
                : item.kind === 'released' && item.value.includes('-')
                  ? formatDateShort(item.value, lang)
                  : item.value;
            return (
              <div key={`${item.kind}-${item.value}`} className="tr-credit">
                <span className="tr-kicker">{t(creditLabel(item.kind))}</span>
                {item.target ? (
                  <button
                    type="button"
                    className="tr-credit__val is-link"
                    onClick={() => item.target && navigate(item.target)}
                  >
                    {display}
                  </button>
                ) : (
                  <span className="tr-credit__val">{display}</span>
                )}
              </div>
            );
          })}
        </div>
      )}

      {liner.tags.length > 0 && (
        <div className="tr-tags">
          <HashIcon size={12} />
          {liner.tags.map((tag) => (
            <span key={tag} data-ui="chip" className="tr-tag">
              {tag}
            </span>
          ))}
        </div>
      )}
    </section>
  );
});
