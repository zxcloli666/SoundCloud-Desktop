import { memo, useEffect, useState } from 'react';
import { rpc } from '../../core';
import type { ThemeCatalogItemView } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import {
  ArrowUpIcon,
  CheckIcon,
  CloseIcon,
  formatBytes,
  loadBundledFont,
  Modal,
  PinIcon,
  RotateCcwIcon,
  SafeImg,
  Switch,
  TrashIcon,
} from '../../ui';
import { SettingsButton } from '../primitives';
import { ThemeSwatch } from './ThemeTile';

export const ThemeDetails = memo(function ThemeDetails({
  item,
  busy,
  onClose,
}: {
  item: ThemeCatalogItemView | null;
  busy: boolean;
  onClose: () => void;
}) {
  const t = useT();
  const [miniFailedUrl, setMiniFailedUrl] = useState<string | null>(null);
  const [miniGameFailedUrl, setMiniGameFailedUrl] = useState<string | null>(null);

  useEffect(() => {
    if (item?.font) void loadBundledFont(item.font);
  }, [item?.font]);

  if (!item) return null;
  const miniNormal =
    item.mini_preview_url && miniFailedUrl !== item.mini_preview_url ? item.mini_preview_url : null;
  const miniGame =
    item.mini_preview_game_url && miniGameFailedUrl !== item.mini_preview_game_url
      ? item.mini_preview_game_url
      : null;
  const canApply = !busy && item.can_apply;
  const shownVersion = item.installed_version ?? item.version;

  const onApply = () => {
    onClose();
    void rpc('themes.try_start', { id: item.id }).catch(() => {});
  };

  return (
    <Modal
      open
      bare
      width={560}
      closeOnEscape={false}
      closeLabel={t('apThemesDismissError')}
      onClose={onClose}
    >
      <div className="ap-modal-hero">
        <SafeImg
          src={item.preview_url}
          alt=""
          decoding="async"
          fallback={
            <ThemeSwatch
              accent={item.accent ?? '#ffffff'}
              background={item.background ?? '#0b0b0e'}
            />
          }
        />
        <button
          type="button"
          className="ap-modal-close"
          aria-label={t('apThemesDismissError')}
          onClick={onClose}
        >
          <CloseIcon size={13} />
        </button>
      </div>

      <div className="ap-modal-body">
        <div className="ap-modal-top">
          <div style={{ minWidth: 0 }}>
            <h3 className="ap-modal-title">{item.name}</h3>
            <div className="ap-modal-meta">
              <span>v{shownVersion}</span>
              {item.author_name && <span>{item.author_name}</span>}
              {item.size > 0 && <span>{formatBytes(item.size)}</span>}
              {item.accent && (
                <span
                  className="ap-modal-dot"
                  title={item.accent}
                  style={{ background: item.accent }}
                />
              )}
              {item.background && (
                <span
                  className="ap-modal-dot"
                  title={item.background}
                  style={{ background: item.background }}
                />
              )}
              {item.font_family && (
                <span style={{ fontFamily: item.font_family, color: 'rgb(var(--ink) / 0.72)' }}>
                  Aa
                </span>
              )}
            </div>
          </div>

          {item.active ? (
            <span className="set-chip" data-tone="accent">
              <CheckIcon size={12} />
              {t('stThemesActive')}
            </span>
          ) : (
            <SettingsButton
              tone="accent"
              disabled={!canApply}
              label={item.installed ? t('stThemesApply') : t('apThemesTry')}
              onClick={onApply}
            />
          )}
        </div>

        {item.description && <p className="ap-modal-desc">{item.description}</p>}

        {(miniNormal || miniGame) && (
          <div className="ap-modal-mini">
            <div className="ap-modal-mini-title">{t('apThemesMiniPreviewTitle')}</div>
            <div className="ap-modal-mini-grid">
              {miniNormal && (
                <div className="ap-modal-mini-card">
                  <div className="ap-modal-mini-frame">
                    <SafeImg
                      src={miniNormal}
                      alt={t('apThemesMiniPreviewNormal')}
                      decoding="async"
                      draggable={false}
                      onError={() => setMiniFailedUrl(miniNormal)}
                    />
                  </div>
                  <span className="ap-modal-mini-label">{t('apThemesMiniPreviewNormal')}</span>
                </div>
              )}
              {miniGame && (
                <div className="ap-modal-mini-card">
                  <div className="ap-modal-mini-frame">
                    <SafeImg
                      src={miniGame}
                      alt={t('apThemesMiniPreviewGame')}
                      decoding="async"
                      draggable={false}
                      onError={() => setMiniGameFailedUrl(miniGame)}
                    />
                  </div>
                  <span className="ap-modal-mini-label">{t('apThemesMiniPreviewGame')}</span>
                </div>
              )}
            </div>
          </div>
        )}

        {item.in_catalog && !item.compatible && (
          <p className="ap-warn-text">{t('apThemesNeedsApp', { version: item.min_app ?? '' })}</p>
        )}

        {item.is_broken && <p className="ap-bad-text">{t('apThemesBroken')}</p>}

        {item.installed && (
          <div className="ap-modal-foot">
            {item.has_update && (
              <SettingsButton
                icon={<ArrowUpIcon size={13} />}
                label={t('apThemesUpdate')}
                disabled={busy}
                onClick={() => void rpc('themes.update', { id: item.id }).catch(() => {})}
              />
            )}
            {item.can_rollback && (
              <SettingsButton
                icon={<RotateCcwIcon size={13} />}
                label={t('apThemesRollback')}
                disabled={busy}
                onClick={() =>
                  void rpc('themes.rollback', { id: item.id, pinned: true }).catch(() => {})
                }
              />
            )}
            <SettingsButton
              tone="danger"
              icon={<TrashIcon size={13} />}
              label={t('stThemesRemove')}
              disabled={busy}
              onClick={() => {
                onClose();
                void rpc('themes.uninstall', { id: item.id }).catch(() => {});
              }}
            />
            <span className="ap-modal-pin">
              <PinIcon size={13} />
              <span>{t('apThemesPin')}</span>
              <Switch
                checked={item.pinned}
                label={t('apThemesPin')}
                onChange={(pinned) =>
                  void rpc('themes.set_pinned', { id: item.id, pinned }).catch(() => {})
                }
              />
            </span>
          </div>
        )}
      </div>
    </Modal>
  );
});
