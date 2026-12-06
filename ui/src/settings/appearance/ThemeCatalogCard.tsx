import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { CatalogTheme, InstalledTheme } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { RefreshIcon, SparklesIcon, Switch } from '../../ui';
import { SettingsBlock, SettingsButton, SettingsCard, SettingsRow } from '../primitives';

const EMPTY_CATALOG: CatalogTheme[] = [];
const EMPTY_INSTALLED: Record<string, InstalledTheme> = {};

export const ThemesCard = memo(function ThemesCard() {
  const t = useT();
  const themes = useSlice('themes.catalog', (c) => c?.themes ?? EMPTY_CATALOG);
  const busy = useSlice('themes.catalog', (c) => c?.busy ?? null);
  const installed = useSlice('themes.installed', (i) => i?.items ?? EMPTY_INSTALLED);
  const activeId = useSlice('themes.installed', (i) => i?.activeId ?? null);
  const enabled = useSlice('themes.installed', (i) => i?.enabled ?? true);
  const autoUpdate = useSlice('themes.installed', (i) => i?.autoUpdate ?? true);
  const [filter, setFilter] = useState('');

  const filtered = filter.trim()
    ? themes.filter((th) => th.name.toLowerCase().includes(filter.trim().toLowerCase()))
    : themes;

  const activateOrInstall = (theme: CatalogTheme) => {
    if (installed[theme.id]) {
      void rpc('themes.activate', { id: theme.id }).catch(() => {});
    } else {
      void rpc('themes.install', { id: theme.id })
        .then(() => rpc('themes.activate', { id: theme.id }))
        .catch(() => {});
    }
  };

  return (
    <SettingsCard
      title={t('stThemesTitle')}
      icon={<SparklesIcon size={17} />}
      action={
        <div className="set-inline-row">
          <SettingsButton
            tone="quiet"
            icon={<RefreshIcon size={13} />}
            label={t('stThemesRefresh')}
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
      <SettingsBlock>
        {themes.length > 8 && (
          <input
            type="text"
            value={filter}
            placeholder={t('stThemesSearch')}
            className="set-input"
            style={{ marginBottom: 10 }}
            onChange={(e) => setFilter(e.target.value)}
          />
        )}
        <div className="set-grid-auto">
          <button
            type="button"
            className="set-tile"
            data-active={!activeId ? 'true' : 'false'}
            onClick={() => void rpc('themes.deactivate').catch(() => {})}
          >
            <div className="set-tile-art" style={{ background: 'var(--set-well)' }} />
            <span className="set-tile-label">{t('stThemesNone')}</span>
          </button>

          {filtered.map((th) => {
            const isActive = activeId === th.id;
            const isInstalled = Boolean(installed[th.id]);
            return (
              <div key={th.id} className="set-tile" data-active={isActive ? 'true' : 'false'}>
                <button
                  type="button"
                  style={{
                    border: 0,
                    background: 'transparent',
                    padding: 0,
                    cursor: 'pointer',
                    textAlign: 'left',
                  }}
                  disabled={busy === th.id}
                  onClick={() => activateOrInstall(th)}
                >
                  <div
                    className="set-tile-art"
                    style={{
                      background: `linear-gradient(135deg, ${th.background ?? '#111116'}, ${th.accent ?? '#ff5500'})`,
                    }}
                  />
                  <div className="set-tile-label">{th.name}</div>
                </button>
                <div className="set-inline-row" style={{ padding: '4px 4px 2px', gap: 4 }}>
                  <button
                    type="button"
                    className="sound-mini-btn"
                    disabled={busy === th.id}
                    onClick={() => activateOrInstall(th)}
                  >
                    {isActive ? t('stThemesActive') : t('stThemesApply')}
                  </button>
                  {isInstalled && !isActive && (
                    <button
                      type="button"
                      className="sound-mini-btn"
                      onClick={() => void rpc('themes.try_start', { id: th.id }).catch(() => {})}
                    >
                      20s
                    </button>
                  )}
                  {isInstalled && (
                    <button
                      type="button"
                      className="sound-mini-btn"
                      onClick={() => void rpc('themes.uninstall', { id: th.id }).catch(() => {})}
                    >
                      {t('stThemesRemove')}
                    </button>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      </SettingsBlock>

      <SettingsRow title={t('stThemesAutoUpdate')}>
        <Switch
          checked={autoUpdate}
          label={t('stThemesAutoUpdate')}
          onChange={(next) =>
            void rpc('themes.set_auto_update', { autoUpdate: next }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});
