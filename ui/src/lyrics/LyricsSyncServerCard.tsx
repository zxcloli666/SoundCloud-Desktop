import { memo } from 'react';
import { rpc, useCapabilities, useSlice } from '../core';
import { useT } from '../i18n';
import { openStar } from '../star';
import { Button, CloudIcon, LoaderIcon, SparklesIcon, StarIcon } from '../ui';

export const LyricsSyncServerCard = memo(function LyricsSyncServerCard({ urn }: { urn: string }) {
  const t = useT();
  const caps = useCapabilities();
  const premium = useSlice('auth.session', (s) => s?.premium ?? false);
  const key = `lyrics:${urn}` as `lyrics:${string}`;
  const own = useSlice(key, (e) => e?.own ?? false);
  const status = useSlice(key, (e) => e?.status ?? null);
  const alignStatus = useSlice(key, (e) => e?.align_status ?? null);
  const alignRequesting = useSlice(key, (e) => e?.align_requesting ?? false);

  const alreadySynced = status === 'synced';
  const available =
    !own && !alreadySynced && (alignStatus === 'available' || alignStatus === 'queued');
  const queued = Boolean(available && (alignRequesting || alignStatus === 'queued'));
  if (!premium && !caps.payments) return null;

  const openBuyStar = () => {
    void rpc('ui.lyrics_sync_close').catch(() => {});
    openStar({ intent: 'buy' });
  };

  const runServer = () => {
    void rpc('lyrics.align', { urn }).catch(() => {});
  };

  return (
    <section
      data-ui="lyrics-sync-option"
      data-mode="server"
      data-state={!available ? 'unavailable' : queued ? 'queued' : 'ready'}
      className={available ? 'ly-sync-card' : 'ly-sync-card is-dim'}
    >
      <div className="ly-sync-card__head">
        <span className="ly-sync-card__icon is-star">
          <CloudIcon size={16} />
        </span>
        <span className="ly-sync-card__title">{t('lySyncServerTitle')}</span>
        <span className="ly-sync-star-pill">
          <StarIcon size={9} filled />
          <span>STAR</span>
        </span>
      </div>

      <p className="ly-sync-card__desc">{t('lySyncServerDesc')}</p>

      {!available && (
        <p className="ly-sync-hint">
          {alreadySynced
            ? t('lySyncServerPlainOnly')
            : own
              ? t('lySyncServerOwnUnavailable')
              : t('lySyncServerUnavailable')}
        </p>
      )}

      <div className="ly-sync-card__foot">
        {!available ? (
          <Button variant="default" size="md" className="ly-sync-card__btn" disabled>
            {t('lySyncStartServer')}
          </Button>
        ) : !premium ? (
          <Button
            variant="star"
            size="md"
            className="ly-sync-card__btn"
            icon={<StarIcon size={12} filled />}
            onClick={openBuyStar}
          >
            {t('lySyncGetStar')}
          </Button>
        ) : (
          <Button
            variant="default"
            size="md"
            className="ly-sync-card__btn"
            disabled={queued}
            icon={
              queued ? <LoaderIcon size={13} className="ly-spin" /> : <SparklesIcon size={13} />
            }
            onClick={runServer}
          >
            {queued ? t('lySyncQueued') : t('lySyncStartServer')}
          </Button>
        )}
      </div>
    </section>
  );
});
