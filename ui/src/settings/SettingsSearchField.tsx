import {
  type KeyboardEvent,
  memo,
  type RefObject,
  useCallback,
  useImperativeHandle,
  useState,
} from 'react';
import { rpc } from '../core';
import { useT } from '../i18n';
import { CloseIcon, SearchIcon } from '../ui';
import { RESULTS_ID, type SearchPaneHandle } from './SettingsSearch';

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

  const sendQuery = (next: string) => {
    const voiceBtn = document.querySelector('[data-ui="voice-mic"]');
    const voiceVisible = Boolean(voiceBtn && voiceBtn.getClientRects().length > 0);
    void rpc('ui.settings_search', { query: next, voiceVisible }).catch(() => {});
  };

  const clear = useCallback(() => {
    setValue('');
    void rpc('ui.settings_search', { query: '', voiceVisible: null }).catch(() => {});
  }, []);

  useImperativeHandle(fieldRef, () => ({ clear }), [clear]);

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
    <div
      data-ui="settings-search"
      style={{
        display: 'flex',
        alignItems: 'center',
        gap: 8,
        height: 36,
        padding: '0 10px',
        border: '1px solid var(--set-line)',
        borderRadius: 10,
        background: 'var(--set-well)',
      }}
    >
      <span style={{ color: 'rgb(var(--ink) / 0.45)', display: 'flex', flex: 'none' }}>
        <SearchIcon size={14} />
      </span>
      <input
        type="text"
        role="combobox"
        aria-expanded={value.trim().length > 0}
        aria-controls={RESULTS_ID}
        value={value}
        placeholder={t('stSearchPlaceholder')}
        onChange={(e) => {
          const next = e.target.value;
          setValue(next);
          sendQuery(next);
        }}
        onKeyDown={onKeyDown}
        style={{
          minWidth: 0,
          flex: 1,
          border: 0,
          background: 'transparent',
          color: 'rgb(var(--ink) / 0.92)',
          fontSize: 13,
          outline: 'none',
        }}
      />
      {value && (
        <button
          type="button"
          data-ui="settings-search-clear"
          aria-label={t('stSearchClear')}
          onClick={clear}
          style={{
            border: 0,
            background: 'transparent',
            color: 'rgb(var(--ink) / 0.5)',
            cursor: 'pointer',
            padding: 2,
            display: 'flex',
          }}
        >
          <CloseIcon size={12} />
        </button>
      )}
    </div>
  );
});
