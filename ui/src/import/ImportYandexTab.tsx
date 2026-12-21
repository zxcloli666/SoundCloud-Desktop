import { memo, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { ImportFailureCode, YmLibrary } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Button, HeartIcon, ListMusicIcon, LoaderIcon } from '../ui';
import { ImportOrderPicker } from './ImportOrderPicker';
import { ERR_KEY } from './importFormat';

const LIKES = 'likes';

export const ImportYandexTab = memo(function ImportYandexTab() {
  const t = useT();
  const ymConnected = useSlice('import.sync', (s) => s?.ym_connected ?? false);
  const [token, setToken] = useState('');
  const [library, setLibrary] = useState<YmLibrary | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [selected, setSelected] = useState(LIKES);

  const connect = async (raw?: string) => {
    setLoading(true);
    setError(null);
    try {
      const arg = raw?.trim() ? { token: raw.trim() } : null;
      const loaded = await rpc('import.ym_library', arg);
      setToken('');
      setLibrary(loaded);
      setSelected(LIKES);
    } catch (err) {
      const code =
        err && typeof err === 'object' && 'code' in err
          ? String((err as { code?: unknown }).code ?? 'unknown')
          : 'unknown';
      const key = ERR_KEY[code as ImportFailureCode] ?? 'impErrUnknown';
      setError(t(key));
    } finally {
      setLoading(false);
    }
  };

  const start = () => {
    if (!library) return;
    if (selected === LIKES) {
      void rpc('import.start', { kind: 'ym_likes' }).catch(() => {});
    } else {
      void rpc('import.start', {
        kind: 'ym_playlist',
        owner: library.owner,
        playlist: selected,
      }).catch(() => {});
    }
  };

  if (!library) {
    return (
      <div className="imp-tab-body">
        {ymConnected && (
          <div className="imp-ym-saved">
            <p className="imp-ym-saved__text">{t('impYmSavedToken')}</p>
            <Button
              variant="primary"
              size="sm"
              disabled={loading}
              icon={loading ? <LoaderIcon size={13} className="sw-spin" /> : undefined}
              onClick={() => void connect()}
            >
              {t('impYmLoadLibrary')}
            </Button>
          </div>
        )}
        <div className="imp-steps-guide">
          <p className="imp-steps-guide__title">{t('impInstructions')}</p>
          <ol className="imp-steps-guide__list">
            <li>{t('impStep1')}</li>
            <li>{t('impStep2')}</li>
            <li>{t('impStep3')}</li>
          </ol>
        </div>
        <div className="imp-token-row">
          <input
            type="password"
            value={token}
            onChange={(e) => setToken(e.target.value)}
            placeholder={t('impTokenPlaceholder')}
            disabled={loading}
            className="imp-input"
          />
          <Button
            variant="primary"
            size="md"
            disabled={!token.trim() || loading}
            icon={loading ? <LoaderIcon size={14} className="sw-spin" /> : undefined}
            onClick={() => void connect(token)}
          >
            {t('impConnect')}
          </Button>
        </div>
        {error && <p className="imp-err-inline">{error}</p>}
        <p className="imp-hint">{t('impLimitHint')}</p>
      </div>
    );
  }

  return (
    <div className="imp-tab-body">
      <div className="imp-ym-list">
        <button
          type="button"
          onClick={() => setSelected(LIKES)}
          className={selected === LIKES ? 'imp-ym-row is-on' : 'imp-ym-row'}
        >
          <span className="imp-ym-row__ico is-accent">
            <HeartIcon size={15} />
          </span>
          <span className="imp-ym-row__title">{t('impLikes')}</span>
        </button>
        {library.playlists.map((playlist) => (
          <button
            key={playlist.kind}
            type="button"
            onClick={() => setSelected(playlist.kind)}
            className={selected === playlist.kind ? 'imp-ym-row is-on' : 'imp-ym-row'}
          >
            <span className="imp-ym-row__ico">
              <ListMusicIcon size={15} />
            </span>
            <span className="imp-ym-row__title">{playlist.title}</span>
            <span className="imp-mono imp-ym-row__count">{playlist.track_count}</span>
          </button>
        ))}
      </div>
      {selected === LIKES && <ImportOrderPicker disabled={false} />}
      <p className="imp-hint">{t('impLimitHint')}</p>
      <div className="imp-form-foot">
        <Button variant="primary" size="md" onClick={start}>
          {t('impStart')}
        </Button>
      </div>
    </div>
  );
});
