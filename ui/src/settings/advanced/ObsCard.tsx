import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { ObsTheme } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { FolderIcon, LinkChainIcon, Switch } from '../../ui';
import {
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';

export const ObsCard = memo(function ObsCard() {
  const t = useT();
  const enabled = useSlice('settings.desktop', (s) => s?.obsEnabled ?? false);
  const server = useSlice('settings.desktop', (s) => s?.obsServer ?? true);
  const port = useSlice('settings.desktop', (s) => s?.obsPort ?? 48555);
  const theme = useSlice('settings.desktop', (s) => s?.obsTheme ?? 'card');
  const progress = useSlice('settings.desktop', (s) => s?.obsProgress ?? true);
  const hidePaused = useSlice('settings.desktop', (s) => s?.obsHidePaused ?? false);
  const txt = useSlice('settings.desktop', (s) => s?.obsTxt ?? false);
  const txtPath = useSlice('settings.desktop', (s) => s?.obsTxtPath ?? '');
  const template = useSlice('settings.desktop', (s) => s?.obsTemplate ?? '{artist} - {title}');
  const running = useSlice('obs.status', (o) => o?.running ?? false);
  const preview = useSlice('obs.status', (o) => o?.preview ?? '');

  const overlayUrl = `http://127.0.0.1:${port}/overlay?theme=${theme}`;

  return (
    <SettingsCard
      title={t('stObsTitle')}
      desc={t('stObsDesc')}
      icon={<LinkChainIcon size={17} />}
      action={
        <div className="set-inline-row">
          {enabled && (
            <SettingsChip tone={running ? 'ok' : undefined}>
              {running ? `:${port}` : 'Off'}
            </SettingsChip>
          )}
          <Switch
            checked={enabled}
            label={t('stObsTitle')}
            onChange={(next) =>
              void rpc('settings.desktop_patch', { obsEnabled: next }).catch(() => {})
            }
          />
        </div>
      }
    >
      {enabled && (
        <>
          <SettingsRow title={t('stObsOverlay')}>
            <Switch
              checked={server}
              label={t('stObsOverlay')}
              onChange={(next) =>
                void rpc('settings.desktop_patch', { obsServer: next }).catch(() => {})
              }
            />
          </SettingsRow>
          {server && (
            <>
              <SettingsRow title={t('stObsTheme')}>
                <SettingsSegmented<ObsTheme>
                  value={theme}
                  options={[
                    { id: 'card', label: 'Card' },
                    { id: 'minimal', label: 'Minimal' },
                    { id: 'vinyl', label: 'Vinyl' },
                  ]}
                  onChange={(next) =>
                    void rpc('settings.desktop_patch', { obsTheme: next }).catch(() => {})
                  }
                />
              </SettingsRow>
              <SettingsRow title={t('stObsProgress')}>
                <Switch
                  checked={progress}
                  label={t('stObsProgress')}
                  onChange={(next) =>
                    void rpc('settings.desktop_patch', { obsProgress: next }).catch(() => {})
                  }
                />
              </SettingsRow>
              <SettingsRow title={t('stObsHidePaused')}>
                <Switch
                  checked={hidePaused}
                  label={t('stObsHidePaused')}
                  onChange={(next) =>
                    void rpc('settings.desktop_patch', { obsHidePaused: next }).catch(() => {})
                  }
                />
              </SettingsRow>
              <SettingsRow title={t('stObsPort')} desc={overlayUrl}>
                <div className="set-inline-row">
                  <input
                    type="number"
                    min={1024}
                    max={65535}
                    value={port}
                    className="set-input"
                    style={{ width: 92 }}
                    onChange={(e) => {
                      const next = Number(e.target.value);
                      if (next >= 1024 && next <= 65535) {
                        void rpc('settings.desktop_patch', { obsPort: next }).catch(() => {});
                      }
                    }}
                  />
                  <SettingsButton
                    label={t('sndEqCopy')}
                    onClick={() => void navigator.clipboard?.writeText(overlayUrl)}
                  />
                </div>
              </SettingsRow>
            </>
          )}
          <SettingsRow title={t('stObsTxtFile')}>
            <Switch
              checked={txt}
              label={t('stObsTxtFile')}
              onChange={(next) =>
                void rpc('settings.desktop_patch', { obsTxt: next }).catch(() => {})
              }
            />
          </SettingsRow>
          {txt && (
            <>
              <SettingsRow title="Path" desc={txtPath || undefined}>
                <SettingsButton
                  icon={<FolderIcon size={13} />}
                  label={t('stObsPickFile')}
                  onClick={() => void rpc('ui.settings_pick_obs_txt').catch(() => {})}
                />
              </SettingsRow>
              <SettingsRow title={t('stObsTemplate')} desc={preview || undefined} stacked>
                <input
                  type="text"
                  value={template}
                  className="set-input"
                  onChange={(e) =>
                    void rpc('settings.desktop_patch', { obsTemplate: e.target.value }).catch(
                      () => {},
                    )
                  }
                />
              </SettingsRow>
            </>
          )}
        </>
      )}
    </SettingsCard>
  );
});
