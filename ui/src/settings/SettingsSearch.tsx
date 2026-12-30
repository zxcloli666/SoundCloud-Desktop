import { memo, type RefObject, useImperativeHandle, useRef, useState } from 'react';
import { isPageVisible, rpc, useSlice } from '../core';
import type { SettingsSearchHit, SettingsSearchView } from '../core/gen/rpc';
import { nextVisibleFrame } from '../core/visibility';
import { useT } from '../i18n';
import { AudioLinesIcon, KeyboardIcon, MicIcon, MoonIcon, SlidersIcon, SparklesIcon } from '../ui';
import { SettingsButton } from './primitives';
import { pageIcon } from './registry';
import { SearchHeader } from './SettingsChrome';

const EMPTY_VIEW: SettingsSearchView = { query: '', results: [], settings_count: 0 };
export const RESULTS_ID = 'settings-search-results';

export type SearchPaneHandle = {
  move: (step: number) => void;
  pick: () => void;
};

function pointerIcon(id: string) {
  switch (id) {
    case 'elsewhere.equalizer':
      return <AudioLinesIcon size={15} />;
    case 'elsewhere.effects':
      return <SparklesIcon size={15} />;
    case 'elsewhere.sleep':
      return <MoonIcon size={15} />;
    case 'elsewhere.shortcuts':
      return <KeyboardIcon size={15} />;
    case 'elsewhere.voice':
      return <MicIcon size={15} />;
    default:
      return <SlidersIcon size={15} />;
  }
}

export function activatePointer(hit: SettingsSearchHit) {
  if (hit.sound) {
    void rpc('ui.open_sound_section', { section: hit.sound }).catch(() => {});
    return;
  }
  if (hit.id === 'elsewhere.shortcuts') {
    void rpc('ui.set_shortcuts_open', { open: true }).catch(() => {});
    return;
  }
  if (hit.trigger) {
    const el = document.querySelector(`[data-ui="${hit.trigger}"]`) as HTMLElement | null;
    el?.click();
  }
}

export function revealHit(hit: SettingsSearchHit) {
  if (!isPageVisible()) return;
  let tries = 0;
  const check = () => {
    if (!isPageVisible()) return;
    const root = document.querySelector('[data-page="settings"]');
    if (!root) return;
    const targets = hit.titles.map((s) => s.toLowerCase()).filter(Boolean);
    const rows =
      hit.kind === 'row'
        ? [
            ...Array.from(root.querySelectorAll('[data-ui="settings-row"]')),
            ...Array.from(root.querySelectorAll('[data-ui="card"]')),
          ]
        : Array.from(root.querySelectorAll('[data-ui="card"], [data-ui="settings-row"]'));
    const match = rows.find((el) => {
      const text = (el.textContent ?? '').toLowerCase();
      return targets.some((needle) => text.includes(needle));
    }) as HTMLElement | undefined;
    if (match) {
      match.closest('.set-stack')?.setAttribute('data-revealed', '');
      match.classList.add('set-flash');
      match.scrollIntoView({ behavior: 'instant', block: 'center' });
      setTimeout(() => match.classList.remove('set-flash'), 1700);
      return;
    }
    tries += 1;
    if (tries < 6) nextVisibleFrame(check);
  };
  nextVisibleFrame(check);
}

export const SettingsSearchPane = memo(function SettingsSearchPane({
  paneRef,
  onChoose,
  onClear,
}: {
  paneRef: RefObject<SearchPaneHandle | null>;
  onChoose: (hit: SettingsSearchHit) => void;
  onClear: () => void;
}) {
  const t = useT();
  const view = useSlice('ui.settings_search', (s) => s ?? EMPTY_VIEW);
  const [cursor, setCursor] = useState({ query: '', index: 0 });
  const active = cursor.query === view.query ? cursor.index : 0;

  const stateRef = useRef({ view, active, onChoose });
  stateRef.current = { view, active, onChoose };

  useImperativeHandle(
    paneRef,
    () => ({
      move: (step: number) => {
        const { view: cur, active: idx } = stateRef.current;
        if (!cur.query.trim() || cur.results.length === 0) return;
        const next = (idx + step + cur.results.length) % cur.results.length;
        setCursor({ query: cur.query, index: next });
      },
      pick: () => {
        const { view: cur, active: idx, onChoose: choose } = stateRef.current;
        if (!cur.query.trim() || cur.results.length === 0) return;
        const hit = cur.results[Math.min(idx, cur.results.length - 1)];
        if (hit) choose(hit);
      },
    }),
    [],
  );

  if (!view.query.trim()) return null;

  return (
    <>
      <SearchHeader count={view.settings_count} />
      {view.results.length === 0 ? (
        <section data-ui="settings-search-results" className="set-panel" style={{ padding: 24 }}>
          <div
            data-ui="settings-search-empty"
            style={{
              display: 'flex',
              flexDirection: 'column',
              alignItems: 'center',
              gap: 10,
              textAlign: 'center',
            }}
          >
            <div style={{ fontSize: 14, fontWeight: 600 }}>{t('stSearchEmpty')}</div>
            <SettingsButton label={t('stSearchClear')} onClick={onClear} />
          </div>
        </section>
      ) : (
        <section data-ui="settings-search-results" className="set-panel" style={{ padding: 6 }}>
          <div
            id={RESULTS_ID}
            role="listbox"
            style={{ display: 'flex', flexDirection: 'column', gap: 2 }}
          >
            {view.results.map((hit, idx) => {
              const isOn = idx === active;
              return (
                <button
                  key={hit.id}
                  type="button"
                  role="option"
                  aria-selected={isOn}
                  data-ui="settings-search-result"
                  data-active={isOn ? 'true' : 'false'}
                  onMouseEnter={() => setCursor({ query: view.query, index: idx })}
                  onClick={() => onChoose(hit)}
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    gap: 12,
                    padding: '10px 12px',
                    border: 0,
                    borderRadius: 10,
                    background: isOn ? 'var(--set-well-hi)' : 'transparent',
                    color: 'rgb(var(--ink) / 0.9)',
                    textAlign: 'left',
                    cursor: 'pointer',
                  }}
                >
                  <span className="set-card-icon">
                    {hit.kind === 'pointer' ? pointerIcon(hit.id) : pageIcon(hit.category)}
                  </span>
                  <div style={{ minWidth: 0, flex: 1 }}>
                    <div style={{ fontSize: 13.5, fontWeight: 600 }}>{hit.title}</div>
                    {hit.desc && (
                      <div className="set-muted set-truncate" style={{ marginTop: 2 }}>
                        {hit.desc}
                      </div>
                    )}
                  </div>
                  {hit.path.length > 0 && <span className="set-chip">{hit.path.join(' · ')}</span>}
                </button>
              );
            })}
          </div>
        </section>
      )}
    </>
  );
});
