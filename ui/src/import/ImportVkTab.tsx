import { memo, useState } from 'react';
import { rpc } from '../core';
import type { ImportFailureCode, VkLibrary } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Button, HeartIcon, ListMusicIcon, LoaderIcon } from '../ui';
import { ERR_KEY } from './importFormat';

const LIKES = 'likes';

export const ImportVkTab = memo(function ImportVkTab() {
  const t = useT();
  const [token, setToken] = useState('');
  const [library, setLibrary] = useState<VkLibrary | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [selected, setSelected] = useState(LIKES);

  const connect = async () => {
    const trimmed = token.trim();
    if (!trimmed) return;
    setLoading(true);
    setError(null);
    try {
      const loaded = await rpc('import.vk_library', { token: trimmed });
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
      void rpc('import.start', { kind: 'vk_likes' }).catch(() => {});
      return;
    }
    const found = library.playlists.find((p) => `${p.owner_id}_${p.id}` === selected);
    if (!found) return;
    void rpc('import.start', {
      kind: 'vk_playlist',
      owner_id: found.owner_id,
      playlist_id: found.id,
      access_key: found.access_key,
      title: found.title,
    }).catch(() => {});
  };

  if (!library) {
    return (
      <div className="imp-tab-body" data-ui="import-vk-tab">
        <div className="imp-steps-guide">
          <p className="imp-steps-guide__title">{t('impVkTitle')}</p>
          <p className="imp-hint">{t('impVkHint')}</p>
        </div>
        <div className="imp-token-row">
          <input
            type="password"
            value={token}
            onChange={(e) => setToken(e.target.value)}
            placeholder={t('impVkTokenPlaceholder')}
            disabled={loading}
            className="imp-input"
          />
          <Button
            variant="primary"
            size="md"
            disabled={!token.trim() || loading}
            icon={loading ? <LoaderIcon size={14} className="sw-spin" /> : undefined}
            onClick={() => void connect()}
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
    <div className="imp-tab-body" data-ui="import-vk-library">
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
        {library.playlists.map((playlist) => {
          const key = `${playlist.owner_id}_${playlist.id}`;
          return (
            <button
              key={key}
              type="button"
              onClick={() => setSelected(key)}
              className={selected === key ? 'imp-ym-row is-on' : 'imp-ym-row'}
            >
              <span className="imp-ym-row__ico">
                <ListMusicIcon size={15} />
              </span>
              <span className="imp-ym-row__title">{playlist.title}</span>
              <span className="imp-mono imp-ym-row__count">{playlist.track_count}</span>
            </button>
          );
        })}
      </div>
      <div className="imp-form-foot">
        <Button variant="primary" size="md" onClick={start}>
          {t('impStart')}
        </Button>
      </div>
    </div>
  );
});
