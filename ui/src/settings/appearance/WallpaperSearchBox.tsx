import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type {
  WallpaperCategory,
  WallpaperHit,
  WallpaperSearchAction,
  WallpaperSource,
  WallpaperSourceMetaView,
} from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CheckIcon, LoaderIcon, LockIcon, SafeImg } from '../../ui';
import { SettingsButton, SettingsSegmented } from '../primitives';

const EMPTY_SOURCES: WallpaperSourceMetaView[] = [];
const EMPTY_COLORS: string[] = [];

function sendAction(action: WallpaperSearchAction) {
  void rpc('ui.appearance_wallpaper_search_action', action).catch(() => {});
}

export const WallpaperSearchBox = memo(function WallpaperSearchBox() {
  const t = useT();
  const sources = useSlice('ui.appearance_meta', (m) => m?.wallpaper_sources ?? EMPTY_SOURCES);
  const colors = useSlice('ui.appearance_meta', (m) => m?.wallpaper_colors ?? EMPTY_COLORS);
  const view = useSlice('ui.appearance_wallpaper_search', (v) => v);
  const pickingId = useSlice('ui.appearance_actions', (a) => a?.wallpaper_picking_id ?? null);

  const [draft, setDraft] = useState(view?.query ?? '');
  const [apiKeyDraft, setApiKeyDraft] = useState('');

  const serverQuery = view?.query ?? '';
  useEffect(() => {
    setDraft(serverQuery);
  }, [serverQuery]);

  if (!view) return null;

  const {
    source,
    category,
    color,
    adult,
    caps,
    key_set: keySet,
    adult_needs_key: adultNeedsKey,
    adult_live: adultLive,
    status,
    items,
    cursor,
  } = view;
  const sourceInfo = sources.find((s) => s.id === source);
  const loading = status === 'loading';
  const failed = status === 'error';

  const onQueryChange = (next: string) => {
    setDraft(next);
    sendAction({ kind: 'set_query', query: next });
  };

  const onPick = (hit: WallpaperHit) => {
    if (pickingId) return;
    void rpc('ui.appearance_wallpaper_download', { url: hit.full, hit_id: hit.id }).catch(() => {});
  };

  const saveKey = () => {
    const trimmed = apiKeyDraft.trim();
    if (!trimmed) return;
    void rpc('wallpaper.set_api_key', { api_key: trimmed })
      .then(() => setApiKeyDraft(''))
      .catch(() => {});
  };

  const clearKey = () => {
    setApiKeyDraft('');
    void rpc('wallpaper.set_api_key', { api_key: '' }).catch(() => {});
  };

  return (
    <div className="ap-wp-search">
      {sources.length > 0 && (
        <SettingsSegmented
          value={source}
          columns={sources.length}
          full
          options={sources.map((s) => ({ id: s.id, label: s.label }))}
          onChange={(next: WallpaperSource) => sendAction({ kind: 'set_source', source: next })}
        />
      )}

      <div className="ap-wp-bar">
        <input
          type="text"
          value={draft}
          onChange={(e) => onQueryChange(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter') sendAction({ kind: 'submit' });
          }}
          placeholder={caps.tag_based ? t('apWpTags') : t('apWpPlaceholder')}
          spellCheck={false}
          className="set-input ap-wp-bar__input"
        />
        {caps.category && (
          <SettingsSegmented
            value={category}
            columns={3}
            options={[
              { id: 'anime', label: t('apWpAnime') },
              { id: 'general', label: t('apWpGeneral') },
              { id: 'people', label: t('apWpPeople') },
            ]}
            onChange={(next: WallpaperCategory) =>
              sendAction({ kind: 'set_category', category: next })
            }
          />
        )}
      </div>

      {caps.color && colors.length > 0 && (
        <div className="ap-wp-colors">
          <span className="set-muted">{t('apWpColor')}</span>
          <SettingsButton
            tone={color === null ? 'accent' : 'default'}
            label={t('apWpAnyColor')}
            onClick={() => sendAction({ kind: 'set_color', color: null })}
          />
          {colors.map((hex) => {
            const on = color === hex;
            return (
              <button
                key={hex}
                type="button"
                aria-label={`#${hex}`}
                aria-pressed={on}
                onClick={() => sendAction({ kind: 'set_color', color: on ? null : hex })}
                className={on ? 'ap-wp-color is-active' : 'ap-wp-color'}
                style={{ backgroundColor: `#${hex}` }}
              />
            );
          })}
        </div>
      )}

      {caps.adult && (
        <div className="ap-stack-sm">
          <div className="set-inline-row">
            <SettingsButton
              tone={adult ? 'accent' : 'default'}
              pressed={adult}
              label="18+"
              onClick={() => sendAction({ kind: 'toggle_adult' })}
            />
            <span className="set-muted">{adult ? t('apWpAdultOn') : t('apWpAdultOff')}</span>
          </div>

          {caps.adult_needs_key && adult && (
            <div className="ap-stack-sm">
              <div className="set-inline-row">
                <LockIcon size={13} />
                <input
                  type="password"
                  value={apiKeyDraft}
                  onChange={(e) => setApiKeyDraft(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') saveKey();
                  }}
                  placeholder={keySet ? t('apWpKeySaved') : t('apWpKeyPlaceholder')}
                  spellCheck={false}
                  autoComplete="off"
                  className="set-input"
                  style={{ flex: 1, minWidth: 160 }}
                />
                <SettingsButton
                  tone="accent"
                  disabled={!apiKeyDraft.trim()}
                  label={t('apWpKeySave')}
                  onClick={saveKey}
                />
                {keySet && (
                  <SettingsButton tone="quiet" label={t('apWpKeyClear')} onClick={clearKey} />
                )}
              </div>
              <p className={adultNeedsKey ? 'ap-warn-text' : 'set-muted'}>
                {adultNeedsKey ? t('apWpKeyNeeded') : t('apWpKeyHint')}
              </p>
            </div>
          )}
        </div>
      )}

      {failed ? (
        <p className="ap-bad-text" style={{ textAlign: 'center', padding: '20px 0' }}>
          {t('apWpError')}
        </p>
      ) : loading && items.length === 0 ? (
        <div className="ap-wp-hits">
          {[0, 1, 2, 3, 4, 5, 6, 7].map((i) => (
            <div key={i} className="ap-wp-hit-skel" />
          ))}
        </div>
      ) : items.length === 0 ? (
        <p className="set-muted" style={{ textAlign: 'center', padding: '20px 0' }}>
          {t('apWpEmpty')}
        </p>
      ) : (
        <div className="ap-wp-hits">
          {items.map((hit) => {
            const busy = pickingId === hit.id;
            return (
              <button
                key={hit.id}
                type="button"
                disabled={pickingId !== null}
                onClick={() => onPick(hit)}
                className="ap-wp-hit"
              >
                <SafeImg src={hit.thumb_url} alt="" loading="lazy" decoding="async" />
                {hit.resolution && <span className="ap-wp-hit__res">{hit.resolution}</span>}
                <span className={busy ? 'ap-wp-hit__hover is-busy' : 'ap-wp-hit__hover'}>
                  {busy ? (
                    <LoaderIcon size={16} className="ap-spin" />
                  ) : (
                    <span className="ap-wp-hit__badge">
                      <CheckIcon size={11} />
                      {t('apWpSet')}
                    </span>
                  )}
                </span>
              </button>
            );
          })}
        </div>
      )}

      <div className="ap-row-between">
        <span className="set-muted">
          {sourceInfo?.label ?? source} · {adultLive ? 'SFW + 18+' : 'SFW'}
        </span>
        {cursor && !loading && (
          <SettingsButton label={t('apWpMore')} onClick={() => sendAction({ kind: 'load_more' })} />
        )}
        {loading && items.length > 0 && <LoaderIcon size={14} className="ap-spin" />}
      </div>
    </div>
  );
});
