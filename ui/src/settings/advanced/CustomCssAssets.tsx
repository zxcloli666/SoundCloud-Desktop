import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { CssAssetItem } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CheckIcon, CloseIcon, ImageIcon, SafeImg } from '../../ui';
import { SettingsButton, SettingsRow } from '../primitives';

const EMPTY_ASSETS: CssAssetItem[] = [];

export const CustomCssAssets = memo(function CustomCssAssets() {
  const t = useT();
  const assets = useSlice('themes.css_assets', (a) => a?.items ?? EMPTY_ASSETS);
  const [copiedName, setCopiedName] = useState<string | null>(null);

  const copyAsset = (name: string, snippet: string) => {
    void navigator.clipboard
      ?.writeText(snippet)
      .then(() => {
        setCopiedName(name);
        window.setTimeout(() => setCopiedName((cur) => (cur === name ? null : cur)), 1600);
      })
      .catch(() => {});
  };

  return (
    <SettingsRow
      title={t('stCssAssets')}
      desc={t('stCssAssetsHint')}
      value={
        <SettingsButton
          label={t('stCssAddAsset')}
          onClick={() => void rpc('ui.settings_add_css_asset').catch(() => {})}
        />
      }
      stacked
    >
      {assets.length > 0 && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
          {assets.map((asset) => {
            const isCopied = copiedName === asset.name;
            return (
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
                <SafeImg
                  src={asset.url}
                  alt={asset.name}
                  style={{ width: 32, height: 32, borderRadius: 6, objectFit: 'cover' }}
                  fallback={
                    <span
                      style={{
                        width: 32,
                        height: 32,
                        borderRadius: 6,
                        display: 'inline-grid',
                        placeItems: 'center',
                        background: 'rgb(var(--ink) / 0.06)',
                      }}
                      aria-hidden="true"
                    >
                      <ImageIcon size={14} />
                    </span>
                  }
                />
                <div style={{ minWidth: 0, flex: 1 }}>
                  <div className="set-truncate" style={{ fontSize: 12.5 }}>
                    {asset.name}
                  </div>
                  <div className="set-mono set-muted">{asset.snippet}</div>
                </div>
                <SettingsButton
                  tone="quiet"
                  icon={isCopied ? <CheckIcon size={12} /> : undefined}
                  label={isCopied ? t('stObsCopied') : t('sndEqCopy')}
                  onClick={() => copyAsset(asset.name, asset.snippet)}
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
            );
          })}
        </div>
      )}
    </SettingsRow>
  );
});
