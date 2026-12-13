import { memo, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useLang, useT } from '../../i18n';
import {
  AlertCircleIcon,
  BracesIcon,
  FileTextIcon,
  SparklesIcon,
  Switch,
  TrashIcon,
} from '../../ui';
import { SettingsButton, SettingsCard, SettingsChip } from '../primitives';
import { CustomCssAssets } from './CustomCssAssets';
import './CustomCss.css';

const DEBOUNCE_MS = 300;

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

[data-ui="sidebar"] {
  background: linear-gradient(180deg, rgba(139, 92, 246, 0.08), transparent);
}

[data-ui="card"] {
  border-radius: 18px;
}
`;

const CSS_GUIDE_EN = 'https://docs.scnative.dev/custom-css';
const CSS_GUIDE_RU = 'https://docs.scnative.dev/ru/custom-css';
const IS_MAC = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform);

export const CustomCssTab = memo(function CustomCssTab() {
  const t = useT();
  const lang = useLang();
  const css = useSlice('settings.desktop', (s) => s?.customCss ?? '');
  const enabled = useSlice('settings.desktop', (s) => s?.customCssEnabled ?? true);
  const blockedCount = useSlice('themes.custom_css', (c) => c?.blockedCount ?? 0);
  const suppressed = useSlice('themes.custom_css', (c) => c?.suppressed ?? false);
  const [draft, setDraft] = useState(css);
  const draftRef = useRef(draft);
  const savedRef = useRef(css);
  const timerRef = useRef<number | null>(null);
  const editorRef = useRef<HTMLTextAreaElement | null>(null);

  useEffect(() => {
    savedRef.current = css;
    if (timerRef.current === null && css !== draftRef.current) {
      draftRef.current = css;
      setDraft(css);
    }
  }, [css]);

  useEffect(() => {
    return () => {
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
        timerRef.current = null;
      }
      if (draftRef.current !== savedRef.current) {
        void rpc('settings.desktop_patch', { customCss: draftRef.current }).catch(() => {});
      }
    };
  }, []);

  const commitNow = (next: string) => {
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
      timerRef.current = null;
    }
    draftRef.current = next;
    savedRef.current = next;
    setDraft(next);
    void rpc('settings.desktop_patch', { customCss: next }).catch(() => {});
  };

  const scheduleSave = (next: string) => {
    draftRef.current = next;
    setDraft(next);
    if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    timerRef.current = window.setTimeout(() => {
      timerRef.current = null;
      savedRef.current = draftRef.current;
      void rpc('settings.desktop_patch', { customCss: draftRef.current }).catch(() => {});
    }, DEBOUNCE_MS);
  };

  const insert = (snippet: string) => {
    const el = editorRef.current;
    const start = el?.selectionStart ?? draftRef.current.length;
    const end = el?.selectionEnd ?? draftRef.current.length;
    const next = draftRef.current.slice(0, start) + snippet + draftRef.current.slice(end);
    scheduleSave(next);
    const caret = start + snippet.length;
    requestAnimationFrame(() => {
      el?.focus();
      el?.setSelectionRange(caret, caret);
    });
  };

  const rescueKeys = IS_MAC ? ['⌘', '⌥', '⇧', 'C'] : ['Ctrl', 'Alt', 'Shift', 'C'];
  const lineCount = draft ? draft.split('\n').length : 0;
  const guideUrl = lang === 'ru' ? CSS_GUIDE_RU : CSS_GUIDE_EN;
  const live = enabled && !suppressed;

  return (
    <SettingsCard
      title={t('stCssTitle')}
      desc={t('stCssDesc')}
      icon={<BracesIcon size={17} />}
      action={
        <div className="set-inline-row">
          {suppressed && <SettingsChip tone="warn">{t('stCssSafeMode')}</SettingsChip>}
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
      <div className="set-css-main">
        <div className="set-css-editor">
          <div className="set-css-editor__head">
            <div className="set-css-editor__file">
              <span className="set-css-editor__name">custom.css</span>
              {draft.trim() && (
                <span className={live ? 'set-css-pill is-live' : 'set-css-pill'}>
                  <span className="set-css-pill__dot" aria-hidden="true" />
                  {live ? t('stCssLive') : t('stCssOff')}
                </span>
              )}
            </div>
            <div className="set-css-editor__acts">
              {!draft.trim() && (
                <button
                  type="button"
                  className="set-css-head-btn"
                  onClick={() => commitNow(EXAMPLE_CSS)}
                >
                  <SparklesIcon size={12} />
                  <span>{t('stCssExample')}</span>
                </button>
              )}
              {draft && (
                <button type="button" className="set-css-head-btn" onClick={() => commitNow('')}>
                  <TrashIcon size={12} />
                  <span>{t('clear')}</span>
                </button>
              )}
            </div>
          </div>
          <textarea
            ref={editorRef}
            value={draft}
            spellCheck={false}
            autoCapitalize="off"
            autoCorrect="off"
            autoComplete="off"
            placeholder={'[data-ui="sidebar"] {\n  background: rgba(255, 85, 0, 0.06);\n}'}
            className="set-css-editor__area"
            onChange={(e) => scheduleSave(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Tab' && !e.shiftKey) {
                e.preventDefault();
                insert('  ');
              }
            }}
          />
          <div className="set-css-editor__foot">
            <span className="set-css-editor__lines">{t('stCssLines', { count: lineCount })}</span>
            {blockedCount > 0 && (
              <span className="set-css-editor__warn">
                <AlertCircleIcon size={12} />
                <span className="set-truncate">{t('stCssBlocked', { count: blockedCount })}</span>
              </span>
            )}
          </div>
        </div>

        <div className="set-css-ref">
          <div className="set-css-ref__row">
            <span className="set-css-ref__label">{t('stCssHooks')}</span>
            <div className="set-css-ref__chips">
              {HOOKS.map((hook) => (
                <button
                  key={hook}
                  type="button"
                  className="set-css-chip"
                  onClick={() => insert(`[data-ui="${hook}"] `)}
                >
                  {hook}
                </button>
              ))}
            </div>
          </div>
          <div className="set-css-ref__row">
            <span className="set-css-ref__label">{t('stCssVars')}</span>
            <div className="set-css-ref__chips">
              {VARS.map((v) => (
                <button
                  key={v}
                  type="button"
                  className="set-css-chip"
                  onClick={() => insert(`var(${v})`)}
                >
                  {v}
                </button>
              ))}
            </div>
          </div>
        </div>
      </div>

      <CustomCssAssets />

      <div className="set-row set-css-rescue">
        <p className="set-css-rescue__text">
          <span>{t('stCssRescue')}</span>
          <span className="set-css-rescue__keys">
            {rescueKeys.map((k) => (
              <kbd key={k} data-ui="kbd" className="set-kbd">
                {k}
              </kbd>
            ))}
          </span>
        </p>
        <SettingsButton
          icon={<FileTextIcon size={13} />}
          label={t('stCssGuide')}
          onClick={() => void rpc('opener.open_url', { url: guideUrl }).catch(() => {})}
        />
      </div>
    </SettingsCard>
  );
});
