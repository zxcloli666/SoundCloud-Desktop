import { memo, useCallback, useEffect, useMemo, useState } from 'react';
import { rpc, useCapabilities, useSlice } from '../core';
import type { CustomFontMetaView, NickStyleView } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { openStar } from '../star';
import { LockIcon, PlusIcon, SparklesIcon, TypeIcon } from '../ui';
import { NickCustomFonts } from './NickCustomFonts';
import { PRESET_NICK_FONTS, useNickCss, useNickStyle } from './useNickStyle';
import './NickStyleEditor.css';

const GRADIENT_PRESETS: ReadonlyArray<{
  key: MessageKey;
  colors: string[];
  glow?: string;
}> = [
  { key: 'nickGradNone', colors: [] },
  { key: 'nickGradNeon', colors: ['#00f5d4', '#ff2a85', '#7b2cbf'], glow: '#ff2a85' },
  { key: 'nickGradCyber', colors: ['#38bdf8', '#a855f7', '#ec4899'], glow: '#a855f7' },
  { key: 'nickGradFlame', colors: ['#ff4d4d', '#f97316', '#facc15'], glow: '#f97316' },
  { key: 'nickGradToxic', colors: ['#22c55e', '#10b981', '#a3e635'], glow: '#22c55e' },
  { key: 'nickGradSunset', colors: ['#f43f5e', '#fb923c', '#fde047'] },
];

export const NickStyleEditor = memo(function NickStyleEditor({
  hidePreview = false,
  onPreviewChange,
}: {
  hidePreview?: boolean;
  onPreviewChange?: (draft: NickStyleView) => void;
}) {
  const t = useT();
  const caps = useCapabilities();
  const user = useSlice('auth.session', (s) => s?.user ?? null);
  const isPremium = useSlice('auth.session', (s) => s?.premium ?? false);
  const subPremium = useSlice('pay.subscription', (s) => s?.premium ?? false);
  const hasStar = isPremium || subPremium;

  const current = useNickStyle(user?.urn);

  const [fontKind, setFontKind] = useState<'default' | 'preset' | 'custom'>('default');
  const [fontId, setFontId] = useState<string | null>(null);
  const [colors, setColors] = useState<string[]>([]);
  const [angle, setAngle] = useState(120);
  const [speed, setSpeed] = useState(4);
  const [glowColor, setGlowColor] = useState('#ff2a85');
  const [glowIntensity, setGlowIntensity] = useState(0);

  const [myFonts, setMyFonts] = useState<CustomFontMetaView[]>([]);
  const [uploadName, setUploadName] = useState('');
  const [busy, setBusy] = useState(false);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  useEffect(() => {
    if (!current) return;
    setFontKind(
      current.font_kind === 'preset' || current.font_kind === 'custom'
        ? current.font_kind
        : 'default',
    );
    setFontId(current.font_id);
    setColors(current.gradient_colors);
    setAngle(current.gradient_angle);
    setSpeed(current.gradient_speed);
    setGlowColor(current.glow_color ?? '#ff2a85');
    setGlowIntensity(current.glow_intensity);
  }, [current]);

  useEffect(() => {
    if (!hasStar) return;
    void rpc('ui.nick_fonts_list')
      .then((list) => setMyFonts(list))
      .catch(() => {});
  }, [hasStar]);

  const previewModel = useMemo<NickStyleView>(
    () => ({
      user_urn: user?.urn ?? 'preview',
      font_kind: fontKind,
      font_id: fontId,
      font_url:
        current?.font_kind === 'custom' && current.font_id === fontId ? current.font_url : null,
      gradient_colors: colors,
      gradient_angle: angle,
      gradient_speed: speed,
      glow_color: glowIntensity > 0 ? glowColor : null,
      glow_intensity: glowIntensity,
    }),
    [user?.urn, fontKind, fontId, current, colors, angle, speed, glowColor, glowIntensity],
  );

  useEffect(() => {
    onPreviewChange?.(previewModel);
  }, [onPreviewChange, previewModel]);

  const previewStyle = useNickCss(hidePreview ? null : previewModel);

  const handleSave = useCallback(() => {
    setBusy(true);
    setStatusMsg(null);
    void rpc('ui.nick_style_save', {
      font_kind: fontKind,
      font_id: fontId,
      gradient_colors: colors,
      gradient_angle: angle,
      gradient_speed: speed,
      glow_color: glowIntensity > 0 ? glowColor : null,
      glow_intensity: glowIntensity,
    })
      .then(() => setStatusMsg(t('nickSaved')))
      .catch((err) => setStatusMsg(err instanceof Error ? err.message : t('nickSaveError')))
      .finally(() => setBusy(false));
  }, [fontKind, fontId, colors, angle, speed, glowColor, glowIntensity, t]);

  const handleReset = useCallback(() => {
    setBusy(true);
    setStatusMsg(null);
    void rpc('ui.nick_style_reset')
      .then(() => {
        setFontKind('default');
        setFontId(null);
        setColors([]);
        setAngle(120);
        setSpeed(4);
        setGlowIntensity(0);
        setStatusMsg(t('nickResetDone'));
      })
      .catch(() => setStatusMsg(t('nickResetError')))
      .finally(() => setBusy(false));
  }, [t]);

  const handleFilePick = useCallback(
    (file: File) => {
      if (file.size > 350 * 1024) {
        setStatusMsg(t('nickFontTooBig'));
        return;
      }
      const name = uploadName.trim() || file.name.replace(/\.(woff2|ttf|otf)$/i, '').slice(0, 40);
      setBusy(true);
      setStatusMsg(t('nickFontUploading'));
      const reader = new FileReader();
      reader.onload = () => {
        const result = typeof reader.result === 'string' ? reader.result : '';
        const b64 = result.includes(',') ? result.split(',')[1]! : result;
        void rpc('ui.nick_font_upload', { name, data_base64: b64 })
          .then((meta) => {
            setUploadName('');
            setMyFonts((prev) => [meta, ...prev]);
            setFontKind('custom');
            setFontId(meta.id);
            setStatusMsg(t('nickFontSent'));
          })
          .catch((err) => setStatusMsg(err instanceof Error ? err.message : t('nickFontFailed')))
          .finally(() => setBusy(false));
      };
      reader.readAsDataURL(file);
    },
    [uploadName, t],
  );

  const handleDeleteFont = useCallback(
    (id: string) => {
      void rpc('ui.nick_font_delete', { id })
        .then(() => {
          setMyFonts((prev) => prev.filter((f) => f.id !== id));
          if (fontKind === 'custom' && fontId === id) {
            setFontKind('default');
            setFontId(null);
          }
        })
        .catch(() => {});
    },
    [fontKind, fontId],
  );

  if (!hasStar) {
    if (!caps.payments) return null;
    return (
      <section className="nick-ed nick-ed--locked" data-ui="nick-style-editor">
        <div className="nick-ed__head">
          <h2 className="nick-ed__title">
            <TypeIcon size={15} />
            <span>{t('nickTitle')}</span>
          </h2>
          <button
            type="button"
            className="nick-ed__save-btn"
            onClick={() => openStar({ intent: 'buy' })}
          >
            <SparklesIcon size={12} />
            <span>{t('nickOpenStar')}</span>
          </button>
        </div>
        <div className="nick-ed__lock-row">
          <LockIcon size={13} />
          <span>{t('nickStarLocked')}</span>
        </div>
      </section>
    );
  }

  return (
    <section className="nick-ed" data-ui="nick-style-editor">
      <div className="nick-ed__head">
        <h2 className="nick-ed__title">
          <TypeIcon size={15} />
          <span>{t('nickTitle')}</span>
        </h2>
        <div className="nick-ed__head-acts">
          {statusMsg && <span className="nick-ed__status">{statusMsg}</span>}
          <button type="button" className="nick-ed__act-btn" disabled={busy} onClick={handleReset}>
            {t('nickReset')}
          </button>
          <button type="button" className="nick-ed__save-btn" disabled={busy} onClick={handleSave}>
            {t('nickSave')}
          </button>
        </div>
      </div>

      {!hidePreview && (
        <div className="nick-ed__preview">
          <span className="nick-ed__preview-name" style={previewStyle}>
            {user?.username ?? 'STAR Nickname'}
          </span>
        </div>
      )}

      <div className="nick-ed__grid">
        <div className="nick-ed__col">
          <div className="nick-ed__label">{t('nickFontTitle')}</div>
          <div className="nick-ed__font-grid">
            <button
              type="button"
              className="nick-ed__font-btn"
              data-active={fontKind === 'default'}
              onClick={() => {
                setFontKind('default');
                setFontId(null);
              }}
            >
              <span className="nick-ed__font-sample">{t('nickFontDefault')}</span>
              <span className="nick-ed__font-tag">{t('nickFontSystem')}</span>
            </button>
            {PRESET_NICK_FONTS.map((f) => (
              <button
                key={f.id}
                type="button"
                className="nick-ed__font-btn"
                data-active={fontKind === 'preset' && fontId === f.id}
                onClick={() => {
                  setFontKind('preset');
                  setFontId(f.id);
                }}
              >
                <span className="nick-ed__font-sample" style={{ fontFamily: f.family }}>
                  {f.label}
                </span>
                <span className="nick-ed__font-tag">{t(f.tagKey)}</span>
              </button>
            ))}
          </div>

          <NickCustomFonts
            fonts={myFonts}
            activeFontId={fontKind === 'custom' ? fontId : null}
            uploadName={uploadName}
            busy={busy}
            onUploadNameChange={setUploadName}
            onFilePick={handleFilePick}
            onSelectFont={(id) => {
              setFontKind('custom');
              setFontId(id);
            }}
            onDeleteFont={handleDeleteFont}
          />
        </div>

        <div className="nick-ed__col">
          <div className="nick-ed__label">{t('nickEffectsTitle')}</div>
          <div className="nick-ed__presets">
            {GRADIENT_PRESETS.map((p) => {
              const isSelected =
                p.colors.length === colors.length && p.colors.every((c, i) => c === colors[i]);
              return (
                <button
                  key={p.key}
                  type="button"
                  className={isSelected ? 'nick-ed__preset-btn is-active' : 'nick-ed__preset-btn'}
                  onClick={() => {
                    setColors(p.colors);
                    if (p.glow) {
                      setGlowColor(p.glow);
                      setGlowIntensity(1);
                    } else if (p.colors.length === 0) {
                      setGlowIntensity(0);
                    }
                  }}
                >
                  {p.colors.length >= 2 && (
                    <span
                      className="nick-ed__swatch"
                      style={{ background: `linear-gradient(120deg, ${p.colors.join(', ')})` }}
                    />
                  )}
                  <span>{t(p.key)}</span>
                </button>
              );
            })}
          </div>

          <div className="nick-ed__colors">
            {colors.map((c, idx) => (
              <label key={idx} className="nick-ed__color-chip">
                <input
                  type="color"
                  value={c}
                  onChange={(e) => {
                    const next = [...colors];
                    next[idx] = e.target.value;
                    setColors(next);
                  }}
                />
                {colors.length > 2 && (
                  <button
                    type="button"
                    className="nick-ed__color-x"
                    onClick={() => setColors(colors.filter((_, i) => i !== idx))}
                  >
                    ×
                  </button>
                )}
              </label>
            ))}
            {colors.length === 0 ? (
              <button
                type="button"
                className="nick-ed__add-btn"
                onClick={() => setColors(['#00f5d4', '#ff2a85'])}
              >
                <PlusIcon size={11} />
                <span>{t('nickCustomColors')}</span>
              </button>
            ) : (
              colors.length < 4 && (
                <button
                  type="button"
                  className="nick-ed__add-btn"
                  onClick={() => setColors([...colors, '#a855f7'])}
                >
                  <PlusIcon size={11} />
                  <span>{t('nickAddColor')}</span>
                </button>
              )
            )}
          </div>

          <div className="nick-ed__sliders">
            <label className="nick-ed__slider-row">
              <div className="nick-ed__slider-head">
                <span>{t('nickSpeed')}</span>
                <span className="nick-ed__slider-val">
                  {speed === 0 ? t('nickSpeedStatic') : speed}
                </span>
              </div>
              <input
                type="range"
                className="nick-ed__range"
                min={0}
                max={10}
                value={speed}
                onChange={(e) => setSpeed(Number(e.target.value))}
              />
            </label>
            <label className="nick-ed__slider-row">
              <div className="nick-ed__slider-head">
                <span>{t('nickAngle')}</span>
                <span className="nick-ed__slider-val">{angle}°</span>
              </div>
              <input
                type="range"
                className="nick-ed__range"
                min={0}
                max={360}
                value={angle}
                onChange={(e) => setAngle(Number(e.target.value))}
              />
            </label>
            <label className="nick-ed__slider-row">
              <div className="nick-ed__slider-head">
                <span>{t('nickGlow')}</span>
                <span className="nick-ed__glow-head">
                  <span className="nick-ed__slider-val">
                    {glowIntensity === 0
                      ? t('nickGlowOff')
                      : glowIntensity === 1
                        ? t('nickGlowSoft')
                        : t('nickGlowBright')}
                  </span>
                  {glowIntensity > 0 && (
                    <span className="nick-ed__glow-color">
                      <input
                        type="color"
                        value={glowColor}
                        onChange={(e) => setGlowColor(e.target.value)}
                      />
                    </span>
                  )}
                </span>
              </div>
              <input
                type="range"
                className="nick-ed__range"
                min={0}
                max={2}
                value={glowIntensity}
                onChange={(e) => setGlowIntensity(Number(e.target.value))}
              />
            </label>
          </div>
        </div>
      </div>
    </section>
  );
});
