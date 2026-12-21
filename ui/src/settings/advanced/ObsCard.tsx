import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { ObsTheme } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { RadioIcon, Switch } from '../../ui';
import { SettingsBlock, SettingsCard, SettingsRow, SettingsSegmented } from '../primitives';
import {
  buildOverlayUrl,
  CopyRow,
  ObsHeaderChip,
  ObsPortRow,
  ObsServerSection,
} from './ObsServerSection';
import { ObsTextPanel } from './ObsTextPanel';

export const ObsCard = memo(function ObsCard() {
  const t = useT();
  const lang = useLang();
  const enabled = useSlice('settings.desktop', (s) => s?.obs_enabled ?? false);
  const server = useSlice('settings.desktop', (s) => s?.obs_server ?? true);
  const port = useSlice('settings.desktop', (s) => s?.obs_port ?? 48555);
  const theme = useSlice('settings.desktop', (s) => s?.obs_theme ?? 'card');
  const progress = useSlice('settings.desktop', (s) => s?.obs_progress ?? true);
  const hidePaused = useSlice('settings.desktop', (s) => s?.obs_hide_paused ?? false);

  const overlayUrl = buildOverlayUrl(port, theme, progress, hidePaused, lang);
  const origin = `http://127.0.0.1:${port}`;

  return (
    <SettingsCard
      title={t('stObsTitle')}
      desc={t('stObsDesc')}
      info={enabled ? t('stObsPrivacy') : undefined}
      icon={<RadioIcon size={17} />}
      action={
        <div className="set-inline-row">
          <ObsHeaderChip enabled={enabled} port={port} />
          <Switch
            checked={enabled}
            label={t('stObsTitle')}
            onChange={(next) =>
              void rpc('settings.desktop_patch', { obs_enabled: next }).catch(() => {})
            }
          />
        </div>
      }
    >
      {!enabled ? (
        <SettingsBlock>
          <span className="set-muted">{t('stObsIntro')}</span>
        </SettingsBlock>
      ) : (
        <>
          <SettingsRow title={t('stObsOverlay')} desc={t('stObsOverlayDesc')}>
            <Switch
              checked={server}
              label={t('stObsOverlay')}
              onChange={(next) =>
                void rpc('settings.desktop_patch', { obs_server: next }).catch(() => {})
              }
            />
          </SettingsRow>
          {server && (
            <>
              <ObsServerSection
                port={port}
                theme={theme}
                progress={progress}
                hidePaused={hidePaused}
              />
              <SettingsRow title={t('stObsTheme')}>
                <SettingsSegmented<ObsTheme>
                  value={theme}
                  options={[
                    { id: 'card', label: t('stObsThemeCard') },
                    { id: 'minimal', label: t('stObsThemeMinimal') },
                    { id: 'vinyl', label: t('stObsThemeVinyl') },
                  ]}
                  onChange={(next) =>
                    void rpc('settings.desktop_patch', { obs_theme: next }).catch(() => {})
                  }
                />
              </SettingsRow>
              <SettingsRow title={t('stObsProgress')} desc={t('stObsProgressDesc')}>
                <Switch
                  checked={progress}
                  label={t('stObsProgress')}
                  onChange={(next) =>
                    void rpc('settings.desktop_patch', { obs_progress: next }).catch(() => {})
                  }
                />
              </SettingsRow>
              <SettingsRow title={t('stObsHidePaused')} desc={t('stObsHidePausedDesc')}>
                <Switch
                  checked={hidePaused}
                  label={t('stObsHidePaused')}
                  onChange={(next) =>
                    void rpc('settings.desktop_patch', { obs_hide_paused: next }).catch(() => {})
                  }
                />
              </SettingsRow>
              <SettingsRow title={t('stObsLink')} desc={t('stObsOverlayHint')} stacked>
                <CopyRow value={overlayUrl} />
              </SettingsRow>
              <ObsPortRow port={port} />
              <SettingsRow title={t('stObsApi')} desc={t('stObsApiDesc')} stacked>
                <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                  <CopyRow label="JSON" value={`${origin}/np.json`} />
                  <CopyRow label="TXT" value={`${origin}/np.txt`} />
                </div>
              </SettingsRow>
            </>
          )}
          <ObsTextPanel />
        </>
      )}
    </SettingsCard>
  );
});
