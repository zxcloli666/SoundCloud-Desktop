import { memo, useRef } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { AlertCircleIcon, FolderIcon, Switch } from '../../ui';
import { SettingsButton, SettingsRow } from '../primitives';

const TOKENS = ['{artist}', '{title}'] as const;

export const ObsTextPanel = memo(function ObsTextPanel() {
  const t = useT();
  const txt = useSlice('settings.desktop', (s) => s?.obs_txt ?? false);
  const txtPath = useSlice('settings.desktop', (s) => s?.obs_txt_path ?? '');
  const template = useSlice('settings.desktop', (s) => s?.obs_template ?? '{artist} - {title}');
  const txtError = useSlice('obs.status', (o) => o?.txt_error ?? null);
  const preview = useSlice('obs.status', (o) => o?.preview ?? '');
  const inputRef = useRef<HTMLInputElement | null>(null);

  const onToggleTxt = (next: boolean) => {
    if (next && !txtPath) {
      void rpc('ui.settings_pick_obs_txt')
        .then((picked) => {
          if (picked) {
            return rpc('settings.desktop_patch', { obs_txt: true });
          }
          return undefined;
        })
        .catch(() => {});
      return;
    }
    void rpc('settings.desktop_patch', { obs_txt: next }).catch(() => {});
  };

  const insertToken = (token: string) => {
    const el = inputRef.current;
    const start = el?.selectionStart ?? template.length;
    const end = el?.selectionEnd ?? template.length;
    const next = template.slice(0, start) + token + template.slice(end);
    void rpc('settings.desktop_patch', { obs_template: next }).catch(() => {});
    const caret = start + token.length;
    requestAnimationFrame(() => {
      el?.focus();
      el?.setSelectionRange(caret, caret);
    });
  };

  return (
    <>
      <SettingsRow title={t('stObsTxtFile')} desc={t('stObsTxtDesc')}>
        <Switch checked={txt} label={t('stObsTxtFile')} onChange={onToggleTxt} />
      </SettingsRow>
      {txt && (
        <>
          <SettingsRow title={t('stObsTxtPath')} desc={txtPath || t('stObsTxtNoFile')}>
            <SettingsButton
              icon={<FolderIcon size={13} />}
              label={txtPath ? t('stObsTxtChange') : t('stObsPickFile')}
              onClick={() => void rpc('ui.settings_pick_obs_txt').catch(() => {})}
            />
          </SettingsRow>
          {txtError && (
            <div className="set-notice" data-tone="bad">
              <span className="set-notice__icon">
                <AlertCircleIcon size={14} />
              </span>
              <span>{t('stObsTxtError', { error: txtError })}</span>
            </div>
          )}
          <SettingsRow
            title={t('stObsTemplate')}
            desc={preview ? t('stObsTxtPreview', { preview }) : t('stObsTemplateHint')}
            stacked
          >
            <input
              ref={inputRef}
              type="text"
              value={template}
              className="set-input set-mono"
              onChange={(e) =>
                void rpc('settings.desktop_patch', { obs_template: e.target.value }).catch(() => {})
              }
            />
            <div className="set-inline-row" style={{ gap: 6 }}>
              {TOKENS.map((token) => (
                <button
                  key={token}
                  type="button"
                  className="sound-mini-btn set-mono"
                  onClick={() => insertToken(token)}
                >
                  {token}
                </button>
              ))}
              <span className="set-muted">{t('stObsTemplateHint')}</span>
            </div>
          </SettingsRow>
        </>
      )}
    </>
  );
});
