import { memo, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useLang, useT } from '../../i18n';
import { AlertCircleIcon, BracesIcon, Switch } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
} from '../primitives';
import { CustomCssAssets } from './CustomCssAssets';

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

  return (
    <SettingsCard
      title={t('stCssTitle')}
      desc={t('stCssDesc')}
      icon={<BracesIcon size={17} />}
      action={
        <div className="set-inline-row">
          {suppressed && <SettingsChip tone="warn">{t('stCssSafeMode')}</SettingsChip>}
          {draft.trim() && (
            <SettingsChip tone={enabled && !suppressed ? 'ok' : undefined}>
              {enabled && !suppressed ? t('stCssLive') : t('stCssOff')}
            </SettingsChip>
          )}
          {draft ? (
            <SettingsButton tone="quiet" label={t('clear')} onClick={() => commitNow('')} />
          ) : (
            <SettingsButton
              tone="quiet"
              label={t('stCssExample')}
              onClick={() => commitNow(EXAMPLE_CSS)}
            />
          )}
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
          value={draft}
          spellCheck={false}
          autoCapitalize="off"
          autoCorrect="off"
          autoComplete="off"
          placeholder={'[data-ui="sidebar"] {\n  background: rgba(255, 85, 0, 0.06);\n}'}
          className="set-textarea"
          onChange={(e) => scheduleSave(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Tab' && !e.shiftKey) {
              e.preventDefault();
              insert('  ');
            }
          }}
        />
        <div className="set-inline-row" style={{ justifyContent: 'space-between', marginTop: 6 }}>
          <span className="set-muted">{t('stCssLines', { count: lineCount })}</span>
          {blockedCount > 0 && (
            <span
              className="set-inline-row"
              style={{ gap: 5, color: 'rgb(var(--warn))', fontSize: 12 }}
            >
              <AlertCircleIcon size={13} />
              <span>{t('stCssBlocked', { count: blockedCount })}</span>
            </span>
          )}
        </div>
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

      <CustomCssAssets />

      <SettingsRow title={t('stCssRescue')}>
        <div className="set-inline-row">
          {rescueKeys.map((k) => (
            <kbd key={k} data-ui="kbd" className="set-kbd">
              {k}
            </kbd>
          ))}
          <SettingsButton
            label={t('stCssGuide')}
            onClick={() => void rpc('opener.open_url', { url: guideUrl }).catch(() => {})}
          />
        </div>
      </SettingsRow>
    </SettingsCard>
  );
});
