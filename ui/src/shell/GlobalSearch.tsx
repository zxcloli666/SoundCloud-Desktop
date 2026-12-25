import { memo, useEffect, useRef, useState } from 'react';
import { rpc, useSlice, useSyncedInput } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { RecognizeTrigger } from '../recognize';
import { navigate, usePathname } from '../router';
import { ClockIcon, CloseIcon, SearchIcon } from '../ui';
import './GlobalSearch.css';

const IS_MAC = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform);

function sameHistory(a: readonly string[], b: readonly string[]): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i += 1) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

export const GlobalSearch = memo(function GlobalSearch() {
  const t = useT();
  const pathname = usePathname();
  const remoteQ = useSlice('library.search', (s) => s?.typed.text ?? '');
  const isUrl = useSlice('library.search', (s) => s?.link != null);
  const history = useSlice('library.search', (s) => s?.history ?? [], sameHistory);
  const [focused, setFocused] = useState(false);
  const inputRef = useRef<HTMLInputElement | null>(null);
  const blurTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const {
    value: q,
    setValue,
    commitNow,
  } = useSyncedInput(remoteQ, (text, now) => {
    void rpc('library.type', { box: 'search', text, now }).catch(() => {});
  });

  useEffect(() => {
    const el = inputRef.current;
    if (!el) return;
    if (document.activeElement === el) setFocused(true);
    const onFocus = () => {
      if (blurTimerRef.current) {
        clearTimeout(blurTimerRef.current);
        blurTimerRef.current = null;
      }
      setFocused(true);
    };
    const onBlur = () => {
      blurTimerRef.current = setTimeout(() => {
        blurTimerRef.current = null;
        setFocused(false);
      }, 150);
    };
    el.addEventListener('focus', onFocus);
    el.addEventListener('blur', onBlur);
    return () => {
      el.removeEventListener('focus', onFocus);
      el.removeEventListener('blur', onBlur);
      if (blurTimerRef.current) clearTimeout(blurTimerRef.current);
    };
  }, []);

  const showHistory = focused && q.trim() === '' && history.length > 0;

  const ensureSearchRoute = () => {
    if (pathname !== '/search') navigate('/search');
  };

  const pick = (item: string) => {
    commitNow(item);
    ensureSearchRoute();
    setFocused(false);
    inputRef.current?.blur();
  };

  return (
    <ProfileScope id="global-search">
      <div data-ui="search" className="sh-search">
        <div className="sh-search__box" data-focused={focused || undefined}>
          <SearchIcon size={17} />
          <input
            ref={inputRef}
            id="global-search-input"
            value={q}
            placeholder={t('searchPlaceholder')}
            spellCheck={false}
            aria-label={t('navSearch')}
            className="sh-search__input"
            onChange={(event) => {
              const next = event.target.value;
              setValue(next);
              if (next) ensureSearchRoute();
            }}
            onKeyDown={(event) => {
              if (event.key === 'Enter') {
                const trimmed = q.trim();
                if (!isUrl && trimmed.length >= 2) {
                  void rpc('library.search_remember', { q: trimmed }).catch(() => {});
                }
                commitNow(q);
                ensureSearchRoute();
                event.currentTarget.blur();
              } else if (event.key === 'Escape') {
                event.currentTarget.blur();
              }
            }}
          />
          {isUrl && <span className="sh-search__url">{t('searchUrlHint')}</span>}
          {q ? (
            <button
              type="button"
              className="sh-search__clear"
              aria-label={t('clear')}
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => commitNow('')}
            >
              <CloseIcon size={14} />
            </button>
          ) : (
            !focused && (
              <kbd className="sh-search__kbd" data-ui="kbd">
                {IS_MAC ? '⌘ K' : 'Ctrl K'}
              </kbd>
            )
          )}
          <RecognizeTrigger />
        </div>

        {showHistory && (
          <div className="sh-search__drop" role="listbox">
            <div className="sh-search__drop-head">
              <span>{t('searchHistory')}</span>
              <button
                type="button"
                className="sh-search__drop-clear"
                onMouseDown={(event) => {
                  event.preventDefault();
                  void rpc('library.search_clear').catch(() => {});
                }}
              >
                {t('searchClearHistory')}
              </button>
            </div>
            {history.slice(0, 8).map((item) => (
              <div
                key={item}
                role="option"
                aria-selected={false}
                className="sh-search__hist-row"
                onMouseDown={(event) => {
                  event.preventDefault();
                  pick(item);
                }}
              >
                <ClockIcon size={13} />
                <span className="sh-search__hist-text">{item}</span>
                <button
                  type="button"
                  className="sh-search__hist-del"
                  aria-label={t('clear')}
                  onMouseDown={(event) => {
                    event.preventDefault();
                    event.stopPropagation();
                    void rpc('library.search_forget', { q: item }).catch(() => {});
                  }}
                >
                  <CloseIcon size={12} />
                </button>
              </div>
            ))}
          </div>
        )}
      </div>
    </ProfileScope>
  );
});
