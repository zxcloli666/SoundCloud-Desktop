import {
  type KeyboardEvent,
  memo,
  type RefObject,
  useCallback,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
} from 'react';
import { rpc } from '../core';
import { useT } from '../i18n';
import { CloseIcon, SearchIcon } from '../ui';
import { RESULTS_ID, type SearchPaneHandle } from './SettingsSearch';

const IS_MAC = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform);

export type SearchFieldHandle = {
  clear: () => void;
};

export const SearchField = memo(function SearchField({
  fieldRef,
  paneRef,
}: {
  fieldRef: RefObject<SearchFieldHandle | null>;
  paneRef: RefObject<SearchPaneHandle | null>;
}) {
  const t = useT();
  const [value, setValue] = useState('');
  const inputRef = useRef<HTMLInputElement | null>(null);

  const sendQuery = (next: string) => {
    const voiceBtn = document.querySelector('[data-ui="voice-mic"]');
    const voiceVisible = Boolean(voiceBtn && voiceBtn.getClientRects().length > 0);
    void rpc('ui.settings_search', { query: next, voice_visible: voiceVisible }).catch(() => {});
  };

  const clear = useCallback(() => {
    setValue('');
    void rpc('ui.settings_search', { query: '', voice_visible: null }).catch(() => {});
  }, []);

  useImperativeHandle(fieldRef, () => ({ clear }), [clear]);

  useEffect(() => {
    const handler = (event: globalThis.KeyboardEvent) => {
      if (event.code !== 'KeyF' || !(event.ctrlKey || event.metaKey)) return;
      if (event.shiftKey || event.altKey) return;
      event.preventDefault();
      event.stopPropagation();
      inputRef.current?.focus();
      inputRef.current?.select();
    };
    window.addEventListener('keydown', handler, true);
    return () => window.removeEventListener('keydown', handler, true);
  }, []);

  const onKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === 'Escape') {
      e.preventDefault();
      clear();
      e.currentTarget.blur();
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      paneRef.current?.move(1);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      paneRef.current?.move(-1);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      paneRef.current?.pick();
    }
  };

  return (
    <div data-ui="settings-search" className="set-search">
      <span className="set-search__icon" aria-hidden="true">
        <SearchIcon size={14} />
      </span>
      <input
        ref={inputRef}
        type="text"
        role="combobox"
        aria-expanded={value.trim().length > 0}
        aria-controls={RESULTS_ID}
        aria-label={t('stSearchPlaceholder')}
        value={value}
        placeholder={t('stSearchPlaceholder')}
        spellCheck={false}
        autoComplete="off"
        className="set-search__input"
        onChange={(e) => {
          const next = e.target.value;
          setValue(next);
          sendQuery(next);
        }}
        onKeyDown={onKeyDown}
      />
      {value ? (
        <button
          type="button"
          data-ui="settings-search-clear"
          aria-label={t('stSearchClear')}
          className="set-search__clear"
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => {
            clear();
            inputRef.current?.focus();
          }}
        >
          <CloseIcon size={12} />
        </button>
      ) : (
        <kbd className="set-search__kbd" data-ui="kbd">
          {IS_MAC ? '⌘ F' : 'Ctrl F'}
        </kbd>
      )}
    </div>
  );
});
