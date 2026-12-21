import { memo, useCallback, useMemo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { ThemeNotice } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { OpenExternalIcon, PaletteIcon, RefreshIcon, Skeleton, Switch } from '../../ui';
import { SettingsButton, SettingsCard, SettingsRow } from '../primitives';
import { ThemeDetails } from './ThemeDetails';
import { ThemeSwatch, ThemeTile } from './ThemeTile';

const NOTICE_KEYS: Record<string, MessageKey> = {
  'themes.updated': 'apThemesUpdatedToast',
  'themes.revoked': 'apThemesRevokedToast',
  'themes.download_failed': 'apThemesDownloadFailed',
  'themes.check_failed': 'apThemesCheckFailed',
  'themes.breaks_ui': 'apThemesBreaksUi',
  'themes.crash_off': 'apThemesCrashOff',
  'themes.font_upload_failed': 'apFontUploadFailed',
  'themes.mini_player_fallback': 'apThemesMiniPlayerFallback',
};

function formatNotice(
  notice: ThemeNotice,
  t: (key: MessageKey, vars?: Record<string, string | number>) => string,
): string {
  const key = NOTICE_KEYS[notice.i18n_key];
  if (key) {
    return t(key, { name: notice.theme_name ?? '', reason: notice.message ?? '' });
  }
  return notice.message || t('apThemesOffline');
}

export const ThemesCard = memo(function ThemesCard() {
  const t = useT();
  const state = useSlice('ui.appearance_themes', (v) => v);
  const meta = useSlice('ui.appearance_meta', (v) => v);
  const desktopAccent = useSlice('settings.desktop', (s) => s?.accent_color);
  const desktopBg = useSlice('settings.desktop', (s) => s?.bg_primary);
  const accent = desktopAccent ?? meta?.default_accent ?? '';
  const bg = desktopBg ?? meta?.default_bg ?? '';
  const [query, setQuery] = useState('');

  const items = state?.items ?? [];
  const needle = query.trim().toLowerCase();
  const shown = useMemo(() => {
    if (!needle) return items;
    return items.filter((item) =>
      `${item.name} ${item.author_name ?? ''} ${item.description}`.toLowerCase().includes(needle),
    );
  }, [items, needle]);

  const openItem = useMemo(
    () => (state?.open_id ? (items.find((item) => item.id === state.open_id) ?? null) : null),
    [items, state?.open_id],
  );

  const openModal = useCallback((id: string) => {
    void rpc('ui.appearance_open_theme', { id }).catch(() => {});
  }, []);

  const closeModal = useCallback(() => {
    void rpc('ui.appearance_close_theme').catch(() => {});
  }, []);

  const status = state?.status ?? 'idle';
  const enabled = state?.enabled ?? true;
  const autoUpdate = state?.auto_update ?? true;
  const plain = state?.plain ?? true;
  const busy = state?.busy ?? null;
  const trial = state?.trial ?? null;
  const error = state?.error ?? null;
  const loading = status === 'loading' && items.length === 0;

  return (
    <SettingsCard
      title={t('stThemesTitle')}
      icon={<PaletteIcon size={17} />}
      action={
        <div className="set-inline-row">
          <SettingsButton
            tone="quiet"
            disabled={status === 'loading'}
            icon={status === 'loading' ? <RefreshIcon size={14} /> : <RefreshIcon size={14} />}
            className={status === 'loading' ? 'ap-spin' : ''}
            onClick={() => void rpc('themes.refresh', { manual: true }).catch(() => {})}
          />
          <Switch
            checked={enabled}
            label={t('stThemesTitle')}
            onChange={(next) => void rpc('themes.set_enabled', { enabled: next }).catch(() => {})}
          />
        </div>
      }
    >
      {trial && (
        <div className="ap-banner ap-banner--warn">
          <span className="ap-banner__text">
            {trial.name} · {trial.remaining_secs}s
          </span>
          <SettingsButton
            tone="accent"
            label={t('apThemesKeep')}
            onClick={() => void rpc('themes.try_keep').catch(() => {})}
          />
          <SettingsButton
            tone="quiet"
            label={t('apThemesRevert')}
            onClick={() => void rpc('themes.try_revert').catch(() => {})}
          />
        </div>
      )}

      {error && (
        <div className="ap-banner ap-banner--bad">
          <span className="ap-banner__text">{formatNotice(error, t)}</span>
          <SettingsButton
            tone="quiet"
            label={t('apThemesDismissError')}
            onClick={() => void rpc('themes.clear_error').catch(() => {})}
          />
        </div>
      )}

      {status === 'error' && (
        <div className="ap-banner">
          <span className="ap-banner__text">{t('apThemesOffline')}</span>
          <SettingsButton
            label={t('apThemesRetry')}
            onClick={() => void rpc('themes.refresh', { manual: true }).catch(() => {})}
          />
        </div>
      )}

      {meta && items.length > meta.catalog_search_from && (
        <input
          type="text"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={t('stThemesSearch')}
          spellCheck={false}
          className="set-input"
        />
      )}

      <div className="ap-catalog-grid">
        {!needle && (
          <button
            type="button"
            data-active={plain ? 'true' : 'false'}
            onClick={() => void rpc('themes.deactivate').catch(() => {})}
            className="set-tile"
          >
            <span className="set-tile-art">
              <ThemeSwatch accent={accent} background={bg} />
            </span>
            <span className="set-tile-label">{t('stThemesNone')}</span>
          </button>
        )}
        {loading && [0, 1, 2].map((k) => <Skeleton key={k} height={112} radius={14} />)}
        {shown.map((item) => (
          <ThemeTile key={item.id} item={item} busy={busy === item.id} onOpen={openModal} />
        ))}
      </div>

      {status === 'ready' && shown.length === 0 && (
        <p className="set-muted" style={{ textAlign: 'center' }}>
          {t(needle ? 'apThemesNotFound' : 'apThemesEmpty')}
        </p>
      )}

      <SettingsRow title={t('stThemesAutoUpdate')}>
        <Switch
          checked={autoUpdate}
          label={t('stThemesAutoUpdate')}
          onChange={(next) =>
            void rpc('themes.set_auto_update', { auto_update: next }).catch(() => {})
          }
        />
      </SettingsRow>

      {state?.guide_url && (
        <button
          type="button"
          className="ap-guide-link"
          onClick={() => void rpc('opener.open_url', { url: state.guide_url }).catch(() => {})}
        >
          <OpenExternalIcon size={12} />
          <span>{t('stThemesGuide')}</span>
        </button>
      )}

      <ThemeDetails
        key={openItem?.id ?? 'closed'}
        item={openItem}
        busy={busy !== null}
        onClose={closeModal}
      />
    </SettingsCard>
  );
});
