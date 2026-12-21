import { memo, useEffect, useMemo, useRef, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { FontMetaView, InterfaceFont } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import {
  CheckIcon,
  CloseIcon,
  LoaderIcon,
  loadAllBundledFonts,
  TypeIcon,
  UploadIcon,
} from '../../ui';
import { SettingsButton, SettingsCard } from '../primitives';
import { ThemeOverrideRow } from './ThemeOverrideRow';

const SAMPLE = 'Aa Бб';
const PROBE_TEXT = 'mmmmmmmmmmlli WQ Жжщ 0123';
const EMPTY_FONTS: FontMetaView[] = [];

function isFontInstalled(name: string): boolean {
  const clean = name.trim();
  if (!clean || typeof document === 'undefined') return false;
  const ctx = document.createElement('canvas').getContext('2d');
  if (!ctx) return true;
  const measure = (family: string) => {
    ctx.font = `32px ${family}`;
    return ctx.measureText(PROBE_TEXT).width;
  };
  return ['monospace', 'serif', 'sans-serif'].some(
    (generic) => measure(`${JSON.stringify(clean)}, ${generic}`) !== measure(generic),
  );
}

const UploadedFontRow = memo(function UploadedFontRow({
  family,
  fileName,
}: {
  family: string;
  fileName: string;
}) {
  const t = useT();
  return (
    <div className="ap-font-uploaded">
      <div className="ap-font-uploaded__meta">
        <div
          className="ap-font-uploaded__name"
          style={{ fontFamily: `"${family}", var(--font-sans)` }}
        >
          {family || fileName}
        </div>
        <div className="ap-font-uploaded__file">{fileName}</div>
      </div>
      <button
        type="button"
        title={t('apFontRemoveFile')}
        aria-label={t('apFontRemoveFile')}
        className="ap-list-btn"
        onClick={() => void rpc('themes.font_remove').catch(() => {})}
      >
        <CloseIcon size={13} />
      </button>
    </div>
  );
});

const CustomFontInput = memo(function CustomFontInput() {
  const t = useT();
  const customName = useSlice('settings.desktop', (s) => s?.custom_font_name ?? '');
  const customFile = useSlice('settings.desktop', (s) => s?.custom_font_file ?? '');
  const maxLen = useSlice('ui.appearance_meta', (m) => m?.font_name_max);
  const picking = useSlice('ui.appearance_actions', (a) => a?.font_picking ?? false);
  const uploadFailed = useSlice('ui.appearance_actions', (a) => a?.font_upload_failed ?? false);
  const [draft, setDraft] = useState(customName);

  useEffect(() => {
    setDraft(customName);
  }, [customName]);

  const trimmed = draft.trim();
  const installed = useMemo(() => (trimmed ? isFontInstalled(trimmed) : null), [trimmed]);

  const onChange = (next: string) => {
    setDraft(next);
    if (!customFile) {
      void rpc('ui.appearance_set_custom_font_name', { name: next }).catch(() => {});
    }
  };

  const commit = () => {
    if (!customFile) {
      void rpc('ui.appearance_set_custom_font_name', { name: draft, immediate: true }).catch(
        () => {},
      );
    }
  };

  const pickFile = () => {
    void rpc('ui.appearance_pick_font', {
      dialog: { title: t('stFontUpload'), label: t('stFontTitle') },
    }).catch(() => {});
  };

  const uploadBtn = (
    <SettingsButton
      disabled={picking}
      icon={picking ? <LoaderIcon size={14} className="ap-spin" /> : <UploadIcon size={14} />}
      label={t('stFontUpload')}
      onClick={pickFile}
    />
  );

  if (customFile) {
    return (
      <div className="ap-stack-sm">
        <UploadedFontRow family={customName} fileName={customFile} />
        <div className="set-inline-row">{uploadBtn}</div>
        {uploadFailed && <p className="ap-warn-text">{t('apFontUploadFailed')}</p>}
      </div>
    );
  }

  return (
    <div className="ap-stack-sm">
      <div className="ap-font-input-wrap">
        <input
          type="text"
          value={draft}
          maxLength={maxLen}
          onChange={(e) => onChange(e.target.value)}
          onBlur={commit}
          onKeyDown={(e) => {
            if (e.key === 'Enter') commit();
          }}
          placeholder={t('apFontCustomPlaceholder')}
          spellCheck={false}
          className="set-input"
          style={
            trimmed ? { fontFamily: `${JSON.stringify(trimmed)}, var(--font-sans)` } : undefined
          }
        />
        {installed !== null && (
          <span className={installed ? 'ap-font-status-icon is-ok' : 'ap-font-status-icon is-warn'}>
            {installed ? <CheckIcon size={14} /> : <CloseIcon size={13} />}
          </span>
        )}
      </div>
      <p className={installed === false ? 'ap-warn-text' : 'set-muted'}>
        {installed === false
          ? t('apFontNotFound')
          : installed
            ? t('apFontFound')
            : t('apFontCustomHint')}
      </p>
      <div className="set-inline-row">{uploadBtn}</div>
      {uploadFailed && <p className="ap-warn-text">{t('apFontUploadFailed')}</p>}
    </div>
  );
});

export const FontCard = memo(function FontCard() {
  const t = useT();
  const font = useSlice('settings.desktop', (s) => s?.interface_font ?? 'inter');
  const customName = useSlice('settings.desktop', (s) => s?.custom_font_name ?? '');
  const overriddenBy = useSlice('themes.font', (f) => f?.overridden_by_theme ?? null);
  const fonts = useSlice('ui.appearance_meta', (m) => m?.fonts ?? EMPTY_FONTS);
  const gridRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const node = gridRef.current;
    if (!node) return;
    if (typeof IntersectionObserver === 'undefined') {
      void loadAllBundledFonts();
      return;
    }
    const io = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) {
          void loadAllBundledFonts();
          io.disconnect();
        }
      },
      { rootMargin: '200px' },
    );
    io.observe(node);
    return () => io.disconnect();
  }, []);

  const selectFont = (id: InterfaceFont) => {
    void rpc('ui.appearance_clear_font_error').catch(() => {});
    void rpc('settings.desktop_patch', { interface_font: id }).catch(() => {});
  };

  const customFamily = customName
    ? `${JSON.stringify(customName)}, var(--font-sans)`
    : 'var(--font-sans)';

  return (
    <SettingsCard title={t('stFontTitle')} desc={t('stFontDesc')} icon={<TypeIcon size={17} />}>
      {overriddenBy && <ThemeOverrideRow label={t('apThemesFontFrom', { name: overriddenBy })} />}
      <div ref={gridRef} className="ap-font-grid">
        {fonts.map((item) => (
          <button
            key={item.id}
            type="button"
            data-active={font === item.id ? 'true' : 'false'}
            aria-pressed={font === item.id}
            onClick={() => selectFont(item.id)}
            className="set-tile"
          >
            <span className="set-tile-art ap-font-sample" style={{ fontFamily: item.family }}>
              {SAMPLE}
            </span>
            <span className="set-tile-label" style={{ textAlign: 'center' }}>
              {item.id === 'system' ? t('apFontSystem') : item.label}
            </span>
          </button>
        ))}
        <button
          type="button"
          data-active={font === 'custom' ? 'true' : 'false'}
          aria-pressed={font === 'custom'}
          onClick={() => selectFont('custom')}
          className="set-tile"
        >
          <span className="set-tile-art ap-font-sample" style={{ fontFamily: customFamily }}>
            {SAMPLE}
          </span>
          <span className="set-tile-label" style={{ textAlign: 'center' }}>
            {t('stFontCustom')}
          </span>
        </button>
      </div>
      {font === 'custom' && <CustomFontInput />}
    </SettingsCard>
  );
});
