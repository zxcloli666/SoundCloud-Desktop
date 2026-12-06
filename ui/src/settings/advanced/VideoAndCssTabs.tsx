import { memo, useRef } from 'react';
import { rpc, useSlice } from '../../core';
import type { CssAssetItem } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { BracesIcon, CloseIcon, Switch } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
} from '../primitives';

const EMPTY_ASSETS: CssAssetItem[] = [];

const HOOKS = [
  'app',
  'titlebar',
  'sidebar',
  'nav-item',
  'search',
  'main',
  'page',
  'player',
  'play-button',
  'queue',
  'lyrics',
  'card',
  'track-card',
  'track-row',
  'playlist-card',
  'artwork',
  'modal',
  'context-menu',
  'button',
  'tab',
  'chip',
  'hero',
  'tray',
] as const;

const VARS = [
  '--color-accent',
  '--bg-primary',
  '--ink',
  '--paper',
  '--surface',
  '--font-sans',
  '--glass-blur',
] as const;

const EXAMPLE_CSS = `:root {
  --color-accent: #8b5cf6 !important;
  --bg-primary: #0b0614 !important;
}

[data-ui="card"] {
  border-radius: 18px;
}
`;

const CSS_GUIDE = 'https://docs.scnative.dev/custom-css';
const IS_MAC = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform);

export const CustomCssTab = memo(function CustomCssTab() {
  const t = useT();
  const css = useSlice('settings.desktop', (s) => s?.customCss ?? '');
  const enabled = useSlice('settings.desktop', (s) => s?.customCssEnabled ?? true);
  const blockedCount = useSlice('themes.custom_css', (c) => c?.blockedCount ?? 0);
  const suppressed = useSlice('themes.custom_css', (c) => c?.suppressed ?? false);
  const assets = useSlice('themes.css_assets', (a) => a?.items ?? EMPTY_ASSETS);
  const editorRef = useRef<HTMLTextAreaElement | null>(null);

  const patchCss = (next: string) => {
    void rpc('settings.desktop_patch', { customCss: next }).catch(() => {});
  };

  const insert = (snippet: string) => {
    const el = editorRef.current;
    const start = el?.selectionStart ?? css.length;
    const end = el?.selectionEnd ?? css.length;
    patchCss(css.slice(0, start) + snippet + css.slice(end));
  };

  const rescueKeys = IS_MAC ? ['⌘', '⌥', '⇧', 'C'] : ['Ctrl', 'Alt', 'Shift', 'C'];

  return (
    <SettingsCard
      title={t('stCssTitle')}
      desc={t('stCssDesc')}
      icon={<BracesIcon size={17} />}
      action={
        <div className="set-inline-row">
          {suppressed && <SettingsChip tone="warn">Safe mode</SettingsChip>}
          <SettingsButton
            tone="quiet"
            label={t('stCssExample')}
            onClick={() => patchCss(EXAMPLE_CSS)}
          />
          <Switch
            checked={enabled}
            label={t('stCssTitle')}
            onChange={(next) =>
              void rpc('settings.desktop_patch', { customCssEnabled: next }).catch(() => {})
            }
          />
        </div>
      }
    >
      <SettingsBlock>
        <textarea
          ref={editorRef}
          value={css}
          placeholder={'[data-ui="sidebar"] {\n  background: rgba(255, 85, 0, 0.06);\n}'}
          className="set-textarea"
          onChange={(e) => patchCss(e.target.value)}
        />
        {blockedCount > 0 && (
          <p className="set-muted" style={{ color: 'rgb(var(--warn))', marginTop: 6 }}>
            {blockedCount} blocked remote URL / @import
          </p>
        )}
        <div style={{ display: 'flex', flexDirection: 'column', gap: 8, marginTop: 10 }}>
          <div className="set-inline-row">
            <span className="set-muted" style={{ minWidth: 80 }}>
              {t('stCssHooks')}
            </span>
            {HOOKS.map((hook) => (
              <button
                key={hook}
                type="button"
                className="sound-mini-btn set-mono"
                onClick={() => insert(`[data-ui="${hook}"] `)}
              >
                {hook}
              </button>
            ))}
          </div>
          <div className="set-inline-row">
            <span className="set-muted" style={{ minWidth: 80 }}>
              {t('stCssVars')}
            </span>
            {VARS.map((v) => (
              <button
                key={v}
                type="button"
                className="sound-mini-btn set-mono"
                onClick={() => insert(`var(${v})`)}
              >
                {v}
              </button>
            ))}
          </div>
        </div>
      </SettingsBlock>

      <SettingsRow
        title={t('stCssAssets')}
        value={
          <SettingsButton
            label={t('stCssAddAsset')}
            onClick={() => void rpc('themes.css_asset_add', null).catch(() => {})}
          />
        }
        stacked
      >
        {assets.length > 0 && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
            {assets.map((asset) => (
              <div
                key={asset.name}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: 10,
                  padding: '6px 10px',
                  borderRadius: 10,
                  background: 'var(--set-well)',
                }}
              >
                <img
                  src={asset.url}
                  alt={asset.name}
                  style={{ width: 32, height: 32, borderRadius: 6, objectFit: 'cover' }}
                />
                <div style={{ minWidth: 0, flex: 1 }}>
                  <div className="set-truncate" style={{ fontSize: 12.5 }}>
                    {asset.name}
                  </div>
                  <div className="set-mono set-muted">{asset.snippet}</div>
                </div>
                <SettingsButton
                  tone="quiet"
                  label={t('sndEqCopy')}
                  onClick={() => void navigator.clipboard?.writeText(asset.snippet)}
                />
                <button
                  type="button"
                  className="set-btn"
                  data-tone="erase"
                  onClick={() =>
                    void rpc('themes.css_asset_remove', { name: asset.name }).catch(() => {})
                  }
                >
                  <CloseIcon size={12} />
                </button>
              </div>
            ))}
          </div>
        )}
      </SettingsRow>

      <SettingsRow title={t('stCssRescue')}>
        <div className="set-inline-row">
          {rescueKeys.map((k) => (
            <kbd key={k} data-ui="kbd" className="set-kbd">
              {k}
            </kbd>
          ))}
          <SettingsButton
            label={t('stCssGuide')}
            onClick={() => void rpc('opener.open_url', { url: CSS_GUIDE }).catch(() => {})}
          />
        </div>
      </SettingsRow>
    </SettingsCard>
  );
});
