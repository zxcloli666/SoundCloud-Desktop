import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import { Button, CheckIcon, imageProxyUrl, SafeImg } from '../ui';
import { ImportPending } from './ImportPending';
import { ImportSyncSwitch } from './ImportSyncSwitch';
import './ImportDone.css';

export const ImportDone = memo(function ImportDone() {
  const t = useT();
  const result = useSlice('import.state', (s) => s?.result ?? null);
  const history = useSlice('import.history', (list) =>
    result ? (list?.find((entry) => entry.id === result.history_id) ?? null) : null,
  );

  if (!result) return null;

  const playlist = result.playlist;
  const cover = playlist?.artwork_url ? imageProxyUrl(playlist.artwork_url, 't200x200') : null;
  const modeLabel =
    result.mode === 'likes'
      ? t('impModeLikes')
      : result.mode === 'existing'
        ? t('impModeExisting')
        : t('impModeCreate');

  const open = () => {
    if (!playlist) return;
    void rpc('import.close_dialog').catch(() => {});
    navigate(`/playlist/${encodeURIComponent(playlist.urn)}`);
  };

  return (
    <div className="imp-done">
      <div className="imp-done__glow" aria-hidden="true" />
      <div className="imp-done__main">
        <div className="imp-done__cover">
          <SafeImg
            src={cover}
            alt=""
            className="imp-done__img"
            fallback={<CheckIcon size={26} />}
          />
        </div>
        <div className="imp-done__info">
          <p className="imp-done__title">{playlist?.title ?? modeLabel}</p>
          <p className="imp-done__count">{t('impSavedCount', { count: result.count })}</p>
          <ImportPending />
        </div>
        <div className="imp-done__btns">
          {playlist && (
            <Button variant="primary" size="md" onClick={open}>
              {t('impOpenPlaylist')}
            </Button>
          )}
          <Button
            variant="ghost"
            size="md"
            onClick={() => void rpc('import.discard').catch(() => {})}
          >
            {t('impAgain')}
          </Button>
        </div>
      </div>
      {history?.sync && (
        <div className="imp-done__sync">
          <ImportSyncSwitch history={history} />
        </div>
      )}
    </div>
  );
});
