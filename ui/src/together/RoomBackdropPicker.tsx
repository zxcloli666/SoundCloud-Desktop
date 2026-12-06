import { memo, useCallback, useState } from 'react';
import { BACKDROP_PRESETS, type BackdropPresetId, backdropPresetOf } from '../assets/backdrops';
import { RpcFailure, rpc, useSlice } from '../core';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import {
  Button,
  CheckIcon,
  CloseIcon,
  ImageIcon,
  imageProxyUrl,
  LoaderIcon,
  Modal,
  StarIcon,
  TriangleAlertIcon,
} from '../ui';
import { roomErrorKey } from './errors';
import './together-backdrop.css';

const PRESET_LABEL: Record<BackdropPresetId, MessageKey> = {
  aurora: 'tgBgPresetAurora',
  vinyl: 'tgBgPresetVinyl',
  'sunset-clouds': 'tgBgPresetSunsetClouds',
  'ocean-rays': 'tgBgPresetOceanRays',
  dunes: 'tgBgPresetDunes',
  'misty-forest': 'tgBgPresetMistyForest',
  'snow-lamp': 'tgBgPresetSnowLamp',
  satin: 'tgBgPresetSatin',
  paper: 'tgBgPresetPaper',
  'peach-clouds': 'tgBgPresetPeachClouds',
  'pastel-lake': 'tgBgPresetPastelLake',
  watercolor: 'tgBgPresetWatercolor',
  'candy-sky': 'tgBgPresetCandySky',
};

export const RoomBackdropPicker = memo(function RoomBackdropPicker() {
  const t = useT();
  const bg = useSlice('ui.together_backdrop', (s) => s);
  const [busyKey, setBusyKey] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);

  const close = useCallback(() => {
    setErr(null);
    void rpc('ui.together_set_backdrop_open', { open: false }).catch(() => {});
  }, []);

  const choosePreset = useCallback(
    async (preset: string | null) => {
      setBusyKey(preset ?? 'none');
      setErr(null);
      try {
        await rpc('rooms.set_backdrop', { preset });
      } catch (e: unknown) {
        if (e instanceof RpcFailure && e.message) setErr(e.message);
        else setErr(t('tgErrGeneric'));
      } finally {
        setBusyKey(null);
      }
    },
    [t],
  );

  const pickPhoto = useCallback(async () => {
    setBusyKey('photo');
    setErr(null);
    try {
      await rpc('rooms.backdrop_pick');
    } catch (e: unknown) {
      if (e instanceof RpcFailure && e.message) setErr(e.message);
      else setErr(t('tgErrGeneric'));
    } finally {
      setBusyKey(null);
    }
  }, [t]);

  const stopUpload = useCallback(() => {
    void rpc('rooms.backdrop_stop').catch(() => {});
  }, []);

  if (!bg?.open) return null;

  const activePreset = backdropPresetOf(bg.presetId);
  const previewBg = activePreset ? activePreset.image : bg.imageSrc;
  const cover = imageProxyUrl(bg.coverRaw, 't200x200');
  const lockAttr =
    bg.lock === 'star'
      ? 'star'
      : bg.lock === 'role'
        ? 'role'
        : bg.lock === 'connecting'
          ? 'pending'
          : undefined;
  const disabled = !bg.canEdit || busyKey !== null;
  const shownErr = err ?? (bg.error ? t(roomErrorKey(bg.error)) : null);

  return (
    <Modal open={bg.open} bare width={540} closeLabel={t('tgBgDone')} onClose={close}>
      <div className="tgb" data-ui="chat-backdrop-picker" data-lock={lockAttr}>
        <div className="tgb__head">
          <h2 className="tgb__title">{t('tgBgTitle')}</h2>
          <button type="button" className="tgb__close" aria-label={t('tgBgDone')} onClick={close}>
            <CloseIcon size={13} />
          </button>
        </div>

        <div className="tgb-preview">
          {previewBg && <img src={previewBg} alt="" className="tgb-preview__bg" />}
          <span className="tgb-preview__scrim" aria-hidden="true" />
          <div className="tgb-preview__bar">
            <span
              className="tgb-preview__cover"
              data-accent={bg.coverAccent !== null ? String(bg.coverAccent) : undefined}
            >
              {cover && <img src={cover} alt="" />}
            </span>
            <div className="tgb-preview__meta">
              <span className="tgb-preview__name">{bg.roomTitle || t('tgTitle')}</span>
              <span className="tgb-preview__sub">
                {t(bg.memberCount === 1 ? 'tgListenersOne' : 'tgListenersOther', {
                  count: bg.memberCount,
                })}
              </span>
            </div>
          </div>
        </div>

        <div className="tgb-grid">
          <button
            type="button"
            disabled={disabled}
            aria-pressed={bg.activeKind === 'none'}
            onClick={() => void choosePreset(null)}
            className={bg.activeKind === 'none' ? 'tgb-tile is-active' : 'tgb-tile'}
          >
            <span className="tgb-tile__none" />
            <span className="tgb-tile__label">{t('tgBgNone')}</span>
            {bg.activeKind === 'none' && (
              <span className="tgb-tile__check">
                <CheckIcon size={10} />
              </span>
            )}
          </button>

          <button
            type="button"
            disabled={disabled && !bg.uploading}
            aria-pressed={bg.activeKind === 'image'}
            onClick={bg.uploading ? stopUpload : () => void pickPhoto()}
            className={bg.activeKind === 'image' ? 'tgb-tile is-active' : 'tgb-tile'}
          >
            {bg.imageSrc ? (
              <img src={bg.imageSrc} alt="" className="tgb-tile__img" />
            ) : (
              <span className="tgb-tile__photo-ico">
                {bg.uploading || busyKey === 'photo' ? (
                  <LoaderIcon size={16} className="tg-spin" />
                ) : (
                  <ImageIcon size={16} />
                )}
              </span>
            )}
            <span className="tgb-tile__label">
              {bg.uploading
                ? t('tgBgCancelUpload')
                : bg.activeKind === 'image'
                  ? t('tgBgPickAgain')
                  : t('tgBgPhoto')}
            </span>
            {bg.activeKind === 'image' && (
              <span className="tgb-tile__check">
                <CheckIcon size={10} />
              </span>
            )}
          </button>

          {BACKDROP_PRESETS.map((preset) => {
            const active = bg.activeKind === 'preset' && bg.presetId === preset.id;
            return (
              <button
                key={preset.id}
                type="button"
                disabled={disabled}
                aria-pressed={active}
                onClick={() => void choosePreset(preset.id)}
                className={active ? 'tgb-tile is-active' : 'tgb-tile'}
              >
                <img
                  src={preset.tile}
                  alt=""
                  draggable={false}
                  decoding="async"
                  loading="lazy"
                  className="tgb-tile__img"
                />
                <span className="tgb-tile__label">{t(PRESET_LABEL[preset.id])}</span>
                {busyKey === preset.id ? (
                  <span className="tgb-tile__check">
                    <LoaderIcon size={10} className="tg-spin" />
                  </span>
                ) : active ? (
                  <span className="tgb-tile__check">
                    <CheckIcon size={10} />
                  </span>
                ) : null}
              </button>
            );
          })}
        </div>

        {bg.lock === 'star' && (
          <div className="tgb-lock" data-ui="chat-backdrop-locked">
            <span className="tgb-lock__ico">
              <StarIcon size={14} filled />
            </span>
            <div className="tgb-lock__text">
              <p className="tgb-lock__title">{t('tgBgStarTitle')}</p>
              <p className="tgb-lock__sub">{t('tgBgStarBody')}</p>
            </div>
            <Button
              variant="primary"
              size="sm"
              onClick={() => {
                close();
                navigate('/star');
              }}
            >
              STAR
            </Button>
          </div>
        )}

        {bg.lock === 'role' && (
          <div className="tgb-lock" data-ui="chat-backdrop-locked">
            <p className="tgb-lock__sub">{t('tgBgLockedRole')}</p>
          </div>
        )}

        {bg.lock === 'connecting' && (
          <div className="tgb-lock" data-ui="chat-backdrop-locked">
            <LoaderIcon size={14} className="tg-spin" />
            <p className="tgb-lock__sub">{t('tgBgLinking')}</p>
          </div>
        )}

        {shownErr && (
          <p role="alert" className="tgb-err">
            <TriangleAlertIcon size={14} />
            <span>{shownErr}</span>
          </p>
        )}
      </div>
    </Modal>
  );
});
