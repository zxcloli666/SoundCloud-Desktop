import { type ChangeEvent, memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { CustomFontMetaView, NickStyleView } from '../core/gen/rpc';
import { openStar } from '../star';
import { Button, LockIcon, SparklesIcon, TrashIcon, UploadIcon } from '../ui';
import { PRESET_NICK_FONTS, useNickCss, useNickStyle } from './useNickStyle';
import './NickStyleEditor.css';

const GRADIENT_PRESETS: ReadonlyArray<{
  label: string;
  colors: string[];
  glow?: string;
}> = [
  { label: 'Без градиента', colors: [] },
  { label: 'Неон', colors: ['#00f5d4', '#ff2a85', '#7b2cbf'], glow: '#ff2a85' },
  { label: 'Кибер', colors: ['#38bdf8', '#a855f7', '#ec4899'], glow: '#a855f7' },
  { label: 'Пламя', colors: ['#ff4d4d', '#f97316', '#facc15'], glow: '#f97316' },
  { label: 'Токсик', colors: ['#22c55e', '#10b981', '#a3e635'], glow: '#22c55e' },
  { label: 'Закат', colors: ['#f43f5e', '#fb923c', '#fde047'] },
];

export const NickStyleEditor = memo(function NickStyleEditor() {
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
  const fileRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    if (!current) return;
    setFontKind(
      current.fontKind === 'preset' || current.fontKind === 'custom' ? current.fontKind : 'default',
    );
    setFontId(current.fontId);
    setColors(current.gradientColors);
    setAngle(current.gradientAngle);
    setSpeed(current.gradientSpeed);
    setGlowColor(current.glowColor ?? '#ff2a85');
    setGlowIntensity(current.glowIntensity);
  }, [current]);

  const loadFonts = useCallback(() => {
    if (!hasStar) return;
    void rpc('ui.nick_fonts_list')
      .then((list) => setMyFonts(list))
      .catch(() => {});
  }, [hasStar]);

  useEffect(() => {
    loadFonts();
  }, [loadFonts]);

  const previewModel = useMemo<NickStyleView>(
    () => ({
      userUrn: user?.urn ?? 'preview',
      fontKind,
      fontId,
      fontUrl: current?.fontKind === 'custom' && current.fontId === fontId ? current.fontUrl : null,
      gradientColors: colors,
      gradientAngle: angle,
      gradientSpeed: speed,
      glowColor: glowIntensity > 0 ? glowColor : null,
      glowIntensity,
    }),
    [user?.urn, fontKind, fontId, current, colors, angle, speed, glowColor, glowIntensity],
  );

  const previewStyle = useNickCss(previewModel);

  if (!hasStar) {
    return (
      <div className="nick-ed">
        <div className="nick-ed__preview">
          <span className="nick-ed__preview-name">{user?.username ?? 'STAR Nickname'}</span>
        </div>
        <div className="nick-ed__footer">
          <span className="nick-ed__status">
            <LockIcon size={13} /> Кастомизация шрифта, переливашки и неона доступна с подпиской
            STAR.
          </span>
          <Button variant="primary" size="sm" onClick={() => openStar()}>
            <SparklesIcon size={13} /> Открыть STAR
          </Button>
        </div>
      </div>
    );
  }

  const handleSave = () => {
    setBusy(true);
    setStatusMsg(null);
    void rpc('ui.nick_style_save', {
      fontKind,
      fontId,
      gradientColors: colors,
      gradientAngle: angle,
      gradientSpeed: speed,
      glowColor: glowIntensity > 0 ? glowColor : null,
      glowIntensity,
    })
      .then(() => setStatusMsg('Стиль ника сохранён'))
      .catch((err) => setStatusMsg(err instanceof Error ? err.message : 'Ошибка сохранения'))
      .finally(() => setBusy(false));
  };

  const handleReset = () => {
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
        setStatusMsg('Стиль сброшен');
      })
      .catch(() => setStatusMsg('Не удалось сбросить стиль'))
      .finally(() => setBusy(false));
  };

  const handleFileChange = (e: ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = '';
    if (!file) return;
    if (file.size > 350 * 1024) {
      setStatusMsg('Файл шрифта больше 350 КБ');
      return;
    }
    const name = uploadName.trim() || file.name.replace(/\.(woff2|ttf|otf)$/i, '').slice(0, 40);
    setBusy(true);
    setStatusMsg('Проверяем и загружаем шрифт...');
    const reader = new FileReader();
    reader.onload = () => {
      const result = typeof reader.result === 'string' ? reader.result : '';
      const b64 = result.includes(',') ? result.split(',')[1]! : result;
      void rpc('ui.nick_font_upload', { name, dataBase64: b64 })
        .then((meta) => {
          setUploadName('');
          setMyFonts((prev) => [meta, ...prev]);
          setFontKind('custom');
          setFontId(meta.id);
          setStatusMsg('Шрифт отправлен на модерацию. После одобрения его увидят все.');
        })
        .catch((err) =>
          setStatusMsg(err instanceof Error ? err.message : 'Шрифт не прошёл проверку'),
        )
        .finally(() => setBusy(false));
    };
    reader.readAsDataURL(file);
  };

  const handleDeleteFont = (id: string) => {
    void rpc('ui.nick_font_delete', { id })
      .then(() => {
        setMyFonts((prev) => prev.filter((f) => f.id !== id));
        if (fontKind === 'custom' && fontId === id) {
          setFontKind('default');
          setFontId(null);
        }
      })
      .catch(() => {});
  };

  return (
    <div className="nick-ed">
      <div className="nick-ed__preview">
        <span className="nick-ed__preview-name" style={previewStyle}>
          {user?.username ?? 'STAR Nickname'}
        </span>
      </div>

      <div>
        <div className="nick-ed__section-title">Шрифт ника</div>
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
            <span className="nick-ed__font-sample">Обычный</span>
            <span className="nick-ed__font-tag">Системный</span>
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
              <span className="nick-ed__font-tag">{f.tag}</span>
            </button>
          ))}
        </div>
      </div>

      <div>
        <div className="nick-ed__section-title">
          Свой шрифт (.woff2 / .ttf / .otf до 350 КБ, с модерацией)
        </div>
        <div className="nick-ed__custom-fonts">
          <div className="nick-ed__upload-row">
            <input
              type="text"
              className="nick-ed__name-input"
              placeholder="Название шрифта"
              maxLength={40}
              value={uploadName}
              onChange={(e) => setUploadName(e.target.value)}
            />
            <input
              ref={fileRef}
              type="file"
              accept=".woff2,.ttf,.otf"
              style={{ display: 'none' }}
              onChange={handleFileChange}
            />
            <Button
              variant="ghost"
              size="sm"
              disabled={busy}
              onClick={() => fileRef.current?.click()}
            >
              <UploadIcon size={13} /> Загрузить шрифт
            </Button>
          </div>
          {myFonts.map((f) => (
            <div key={f.id} className="nick-ed__custom-item">
              <button
                type="button"
                className="nick-ed__preset-btn"
                style={{
                  borderColor:
                    fontKind === 'custom' && fontId === f.id ? 'var(--accent, #ff5500)' : undefined,
                }}
                disabled={f.status === 'rejected'}
                onClick={() => {
                  setFontKind('custom');
                  setFontId(f.id);
                }}
              >
                <span>{f.name}</span>
                <span className="nick-ed__font-tag">
                  {f.status === 'approved'
                    ? 'Одобрен'
                    : f.status === 'rejected'
                      ? `Отклонён${f.rejectReason ? `: ${f.rejectReason}` : ''}`
                      : 'На проверке'}
                </span>
              </button>
              <Button variant="ghost" size="xs" onClick={() => handleDeleteFont(f.id)}>
                <TrashIcon size={13} />
              </Button>
            </div>
          ))}
        </div>
      </div>

      <div>
        <div className="nick-ed__section-title">Переливающийся градиент и неон</div>
        <div className="nick-ed__presets">
          {GRADIENT_PRESETS.map((p) => (
            <button
              key={p.label}
              type="button"
              className="nick-ed__preset-btn"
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
              <span>{p.label}</span>
            </button>
          ))}
        </div>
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
                className="nick-ed__font-tag"
                onClick={() => setColors(colors.filter((_, i) => i !== idx))}
              >
                ×
              </button>
            )}
          </label>
        ))}
        {colors.length === 0 ? (
          <Button variant="ghost" size="xs" onClick={() => setColors(['#00f5d4', '#ff2a85'])}>
            + Свои цвета
          </Button>
        ) : (
          colors.length < 4 && (
            <Button variant="ghost" size="xs" onClick={() => setColors([...colors, '#a855f7'])}>
              + Цвет
            </Button>
          )
        )}
      </div>

      <div className="nick-ed__sliders">
        <label className="nick-ed__slider-row">
          <span>Скорость перелива: {speed === 0 ? 'статичный' : speed}</span>
          <input
            type="range"
            min={0}
            max={10}
            value={speed}
            onChange={(e) => setSpeed(Number(e.target.value))}
          />
        </label>
        <label className="nick-ed__slider-row">
          <span>Угол градиента: {angle}°</span>
          <input
            type="range"
            min={0}
            max={360}
            value={angle}
            onChange={(e) => setAngle(Number(e.target.value))}
          />
        </label>
        <label className="nick-ed__slider-row">
          <span>
            Неоновое свечение:{' '}
            {glowIntensity === 0 ? 'выкл' : glowIntensity === 1 ? 'мягкое' : 'яркое'}
          </span>
          <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
            <input
              type="range"
              min={0}
              max={2}
              value={glowIntensity}
              onChange={(e) => setGlowIntensity(Number(e.target.value))}
            />
            {glowIntensity > 0 && (
              <input
                type="color"
                value={glowColor}
                onChange={(e) => setGlowColor(e.target.value)}
              />
            )}
          </div>
        </label>
      </div>

      <div className="nick-ed__footer">
        <span className="nick-ed__status">{statusMsg ?? ''}</span>
        <div style={{ display: 'flex', gap: 8 }}>
          <Button variant="ghost" size="sm" disabled={busy} onClick={handleReset}>
            Сбросить
          </Button>
          <Button variant="primary" size="sm" disabled={busy} onClick={handleSave}>
            Сохранить стиль
          </Button>
        </div>
      </div>
    </div>
  );
});
