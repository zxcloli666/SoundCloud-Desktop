import { memo, useCallback, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import { SyncStatusChip } from '../sync';
import {
  ActivityIcon,
  CheckIcon,
  RotateCcwIcon,
  useFormatBytes,
  WifiIcon,
  WifiOffIcon,
} from '../ui';
import './OfflineHead.css';

const OfflineNetChips = memo(function OfflineNetChips() {
  const t = useT();
  const offline = useSlice('api.hosts', (h) => h?.offline ?? false);
  const bypass = useSlice('api.hosts', (h) => h?.offline_bypass ?? false);
  const net = useSlice('api.hosts', (h) => h?.net ?? 'ok');
  const probing = useSlice('api.hosts', (h) => h?.probing ?? false);
  const checking = useSlice('netcheck.state', (s) => s?.running ?? false);
  const verdict = useSlice('netcheck.state', (s) => s?.report?.verdict ?? null);
  const [trying, setTrying] = useState(false);

  const online = !offline;

  useEffect(() => {
    if (!trying || probing) return;
    setTrying(false);
    if (online) navigate('/home');
  }, [trying, probing, online]);

  const onTryOnline = useCallback(() => {
    setTrying(true);
    void rpc('ui.offline_try_online')
      .then((ok) => {
        if (ok) navigate('/home');
      })
      .catch(() => setTrying(false));
  }, []);

  const onCheckNet = useCallback(() => {
    void rpc('netcheck.run').catch(() => {});
  }, []);

  const label = online
    ? t('offNetOnline')
    : bypass
      ? t('offNetChosen')
      : net === 'no_internet'
        ? t('offNetNoInternet')
        : t('offNetServerDown');

  return (
    <div className="off-head__chips">
      <SyncStatusChip enabled={online} quietWhenSynced />
      <span className="off-chip" data-ui="chip">
        <span className={online ? 'off-chip__dot off-anim is-online' : 'off-chip__dot'} />
        {online ? <WifiIcon size={11} /> : <WifiOffIcon size={11} />}
        <span>{label}</span>
      </span>
      {!online && (
        <button
          type="button"
          onClick={onTryOnline}
          disabled={probing || trying}
          className="off-chip off-chip--btn"
        >
          <span className={probing || trying ? 'off-chip__spin' : undefined}>
            <RotateCcwIcon size={12} />
          </span>
          <span>{t('offTryOnline')}</span>
        </button>
      )}
      {!online && (
        <button
          type="button"
          onClick={onCheckNet}
          disabled={checking}
          className={
            verdict === 'ok' ? 'off-chip off-chip--btn off-chip--ok' : 'off-chip off-chip--btn'
          }
        >
          {verdict === 'ok' ? <CheckIcon size={11} /> : <ActivityIcon size={12} />}
          <span>{t('offNetCheck')}</span>
        </button>
      )}
    </div>
  );
});

export const OfflineHead = memo(function OfflineHead() {
  const t = useT();
  const formatBytes = useFormatBytes();
  const cachedCount = useSlice('ui.offline_head', (h) => h?.cached_count ?? 0);
  const likedCachedCount = useSlice('ui.offline_head', (h) => h?.liked_cached_count ?? 0);
  const totalBytes = useSlice('ui.offline_head', (h) => h?.total_bytes ?? 0);

  return (
    <header className="off-head">
      <div>
        <h1 className="off-head__title">{t('offTitle')}</h1>
        <div className="off-head__stats">
          <div className="off-stat">
            <div className="off-stat__val">{cachedCount}</div>
            <div className="off-stat__lbl">{t('offCachedTitle')}</div>
          </div>
          <div className="off-stat">
            <div className="off-stat__val">{likedCachedCount}</div>
            <div className="off-stat__lbl">{t('offLikesTitle')}</div>
          </div>
          <div className="off-stat">
            <div className="off-stat__val">{formatBytes(totalBytes)}</div>
            <div className="off-stat__lbl">{t('offStoreTitle')}</div>
          </div>
        </div>
      </div>

      <OfflineNetChips />
    </header>
  );
});
