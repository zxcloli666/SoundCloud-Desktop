import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { CssAssetItem } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CheckIcon, CopyIcon, ImageIcon, SafeImg, TrashIcon, UploadIcon } from '../../ui';
import { SettingsButton } from '../primitives';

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
    <div data-ui="settings-row" className="set-row set-css-assets">
      <div className="set-css-assets__head">
        <div className="set-css-assets__titles">
          <p className="set-css-assets__title">{t('stCssAssets')}</p>
          <p className="set-css-assets__hint">{t('stCssAssetsHint')}</p>
        </div>
        <SettingsButton
          icon={<UploadIcon size={13} />}
          label={t('stCssAddAsset')}
          onClick={() => void rpc('ui.settings_add_css_asset').catch(() => {})}
        />
      </div>

      {assets.length > 0 && (
        <div className="set-css-assets__list">
          {assets.map((asset) => {
            const isCopied = copiedName === asset.name;
            return (
              <div key={asset.name} className="set-css-asset">
                <div className="set-css-asset__thumb">
                  <SafeImg
                    src={asset.url}
                    alt={asset.name}
                    className="set-css-asset__img"
                    fallback={
                      <span className="set-css-asset__fb" aria-hidden="true">
                        <ImageIcon size={14} />
                      </span>
                    }
                  />
                </div>
                <div className="set-css-asset__info">
                  <div className="set-css-asset__name">{asset.name}</div>
                  <div className="set-css-asset__snip">{asset.snippet}</div>
                </div>
                <button
                  type="button"
                  className="set-css-asset__btn"
                  title={isCopied ? t('stObsCopied') : t('stCssAssetCopy')}
                  aria-label={t('stCssAssetCopy')}
                  onClick={() => copyAsset(asset.name, asset.snippet)}
                >
                  {isCopied ? <CheckIcon size={14} /> : <CopyIcon size={14} />}
                </button>
                <button
                  type="button"
                  className="set-css-asset__btn"
                  title={t('stCssAssetRemove')}
                  aria-label={t('stCssAssetRemove')}
                  onClick={() =>
                    void rpc('themes.css_asset_remove', { name: asset.name }).catch(() => {})
                  }
                >
                  <TrashIcon size={14} />
                </button>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
});
