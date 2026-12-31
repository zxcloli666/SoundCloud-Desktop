import { memo, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { GenreChip } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Chip } from './Chip';
import { CheckIcon, ClockIcon, DiscIcon, GlobeIcon } from './Icons';
import { Menu } from './Menu';
import './WaveFilters.css';

const EMPTY_STRINGS: string[] = [];

const WAVE_LANGUAGES: ReadonlyArray<{ code: string; name: string }> = [
  { code: 'en', name: 'English' },
  { code: 'ru', name: 'Русский' },
  { code: 'es', name: 'Español' },
  { code: 'de', name: 'Deutsch' },
  { code: 'fr', name: 'Français' },
  { code: 'it', name: 'Italiano' },
  { code: 'pt', name: 'Português' },
  { code: 'ja', name: '日本語' },
  { code: 'ko', name: '한국어' },
  { code: 'tr', name: 'Türkçe' },
  { code: 'pl', name: 'Polski' },
  { code: 'uk', name: 'Українська' },
];

export const WaveHideListenedToggle = memo(function WaveHideListenedToggle() {
  const t = useT();
  const hideListened = useSlice('settings.core', (s) => s?.soundwave_hide_listened ?? false);
  return (
    <Chip
      toggle
      active={hideListened}
      icon={<ClockIcon size={12} />}
      label={t('homeHideListened')}
      onClick={() =>
        void rpc('settings.patch', { soundwave_hide_listened: !hideListened }).catch(() => {})
      }
    />
  );
});

export type WaveFilterDraftProps = {
  value?: ReadonlyArray<string>;
  onChange?: (next: string[]) => void;
};

export const WaveGenreFilter = memo(function WaveGenreFilter({
  value,
  onChange,
}: WaveFilterDraftProps = {}) {
  const t = useT();
  const stored = useSlice('settings.core', (s) => s?.soundwave_genres ?? EMPTY_STRINGS);
  const selected = onChange ? (value ?? EMPTY_STRINGS) : stored;
  const [open, setOpen] = useState(false);
  const [genres, setGenres] = useState<ReadonlyArray<GenreChip>>([]);
  const btnRef = useRef<HTMLButtonElement | null>(null);

  useEffect(() => {
    if (!open || genres.length > 0) return;
    let alive = true;
    void rpc('library.genres')
      .then((list) => {
        if (alive && list) setGenres(list);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [open, genres.length]);

  const apply = (next: string[]) => {
    if (onChange) {
      onChange(next);
      return;
    }
    void rpc('settings.patch', { soundwave_genres: next }).catch(() => {});
  };

  const toggle = (key: string) => {
    const next = selected.includes(key)
      ? selected.filter((item) => item !== key)
      : [...selected, key];
    apply(next);
  };

  const count = selected.length;

  return (
    <>
      <Chip
        ref={btnRef}
        icon={<DiscIcon size={12} />}
        label={count === 0 ? t('homeAllGenres') : String(count)}
        active={count > 0}
        title={t('homeGenres')}
        onClick={() => setOpen((v) => !v)}
      />
      <Menu
        open={open}
        anchorRef={btnRef}
        align="end"
        width={256}
        ariaLabel={t('homeGenres')}
        onClose={() => setOpen(false)}
      >
        <div className="wf-pop">
          <div className="wf-pop__head">
            <span className="wf-pop__title">{t('homeGenres')}</span>
            {count > 0 && (
              <button type="button" className="wf-pop__clear" onClick={() => apply([])}>
                {t('clear')}
              </button>
            )}
          </div>
          <div className="wf-pop__grid">
            {genres.map((g) => {
              const active = selected.includes(g.key);
              return (
                <button
                  key={g.key}
                  type="button"
                  aria-pressed={active}
                  onClick={() => toggle(g.key)}
                  className={active ? 'wf-pill is-active' : 'wf-pill'}
                  style={
                    active
                      ? { background: `color-mix(in srgb, ${g.color} 28%, transparent)` }
                      : undefined
                  }
                >
                  <span className="wf-pill__dot" style={{ background: g.color }} />
                  {g.label}
                </button>
              );
            })}
          </div>
        </div>
      </Menu>
    </>
  );
});

export const WaveLanguageFilter = memo(function WaveLanguageFilter({
  value,
  onChange,
}: WaveFilterDraftProps = {}) {
  const t = useT();
  const stored = useSlice('settings.core', (s) => s?.soundwave_languages ?? EMPTY_STRINGS);
  const selected = onChange ? (value ?? EMPTY_STRINGS) : stored;
  const [open, setOpen] = useState(false);
  const btnRef = useRef<HTMLButtonElement | null>(null);
  const count = selected.length;

  const apply = (next: string[]) => {
    if (onChange) {
      onChange(next);
      return;
    }
    void rpc('settings.patch', { soundwave_languages: next }).catch(() => {});
  };

  const toggle = (code: string) => {
    const next = selected.includes(code)
      ? selected.filter((item) => item !== code)
      : [...selected, code];
    apply(next);
  };

  return (
    <>
      <Chip
        ref={btnRef}
        icon={<GlobeIcon size={12} />}
        label={count === 0 ? t('homeAllLanguages') : `${count} ${t('homeLangShort')}`}
        active={count > 0}
        title={t('homeLanguages')}
        onClick={() => setOpen((v) => !v)}
      />
      <Menu
        open={open}
        anchorRef={btnRef}
        align="end"
        width={236}
        ariaLabel={t('homeLanguages')}
        onClose={() => setOpen(false)}
      >
        <div className="wf-pop">
          <div className="wf-pop__head">
            <span className="wf-pop__title">{t('homeLanguages')}</span>
            {count > 0 && (
              <button type="button" className="wf-pop__clear" onClick={() => apply([])}>
                {t('clear')}
              </button>
            )}
          </div>
          <div className="wf-pop__list">
            {WAVE_LANGUAGES.map((lang) => {
              const active = selected.includes(lang.code);
              return (
                <button
                  key={lang.code}
                  type="button"
                  onClick={() => toggle(lang.code)}
                  className={active ? 'wf-lang is-active' : 'wf-lang'}
                >
                  <span className="wf-lang__left">
                    <span className="wf-lang__code">{lang.code}</span>
                    {lang.name}
                  </span>
                  {active && <CheckIcon size={12} />}
                </button>
              );
            })}
          </div>
        </div>
      </Menu>
    </>
  );
});
