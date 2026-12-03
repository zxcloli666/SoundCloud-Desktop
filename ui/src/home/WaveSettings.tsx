import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { GenreChip } from '../core/gen/rpc';
import { useT } from '../i18n';
import { navigate } from '../router';
import {
  AudioLinesIcon,
  CheckIcon,
  Chip,
  ClockIcon,
  DiscIcon,
  GlobeIcon,
  HeartIcon,
  Menu,
  RefreshIcon,
  SlidersIcon,
} from '../ui';
import './WaveSettings.css';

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

const GenreFilter = memo(function GenreFilter() {
  const t = useT();
  const selected = useSlice('settings.core', (s) => s?.soundwaveGenres ?? EMPTY_STRINGS);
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

  const toggle = (key: string) => {
    const next = selected.includes(key)
      ? selected.filter((item) => item !== key)
      : [...selected, key];
    void rpc('settings.patch', { soundwaveGenres: next }).catch(() => {});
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
        <div className="ws-pop">
          <div className="ws-pop__head">
            <span className="ws-pop__title">{t('homeGenres')}</span>
            {count > 0 && (
              <button
                type="button"
                className="ws-pop__clear"
                onClick={() => void rpc('settings.patch', { soundwaveGenres: [] }).catch(() => {})}
              >
                {t('clear')}
              </button>
            )}
          </div>
          <div className="ws-pop__grid">
            {genres.map((g) => {
              const active = selected.includes(g.key);
              return (
                <button
                  key={g.key}
                  type="button"
                  aria-pressed={active}
                  onClick={() => toggle(g.key)}
                  className={active ? 'ws-pill is-active' : 'ws-pill'}
                  style={
                    active
                      ? { background: `color-mix(in srgb, ${g.color} 28%, transparent)` }
                      : undefined
                  }
                >
                  <span className="ws-pill__dot" style={{ background: g.color }} />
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

const LanguageFilter = memo(function LanguageFilter() {
  const t = useT();
  const selected = useSlice('settings.core', (s) => s?.soundwaveLanguages ?? EMPTY_STRINGS);
  const [open, setOpen] = useState(false);
  const btnRef = useRef<HTMLButtonElement | null>(null);
  const count = selected.length;

  const toggle = (code: string) => {
    const next = selected.includes(code)
      ? selected.filter((item) => item !== code)
      : [...selected, code];
    void rpc('settings.patch', { soundwaveLanguages: next }).catch(() => {});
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
        <div className="ws-pop">
          <div className="ws-pop__head">
            <span className="ws-pop__title">{t('homeLanguages')}</span>
            {count > 0 && (
              <button
                type="button"
                className="ws-pop__clear"
                onClick={() =>
                  void rpc('settings.patch', { soundwaveLanguages: [] }).catch(() => {})
                }
              >
                {t('clear')}
              </button>
            )}
          </div>
          <div className="ws-pop__list">
            {WAVE_LANGUAGES.map((lang) => {
              const active = selected.includes(lang.code);
              return (
                <button
                  key={lang.code}
                  type="button"
                  onClick={() => toggle(lang.code)}
                  className={active ? 'ws-lang is-active' : 'ws-lang'}
                >
                  <span className="ws-lang__left">
                    <span className="ws-lang__code">{lang.code}</span>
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

export const WaveSettings = memo(function WaveSettings() {
  const t = useT();
  const fetching = useSlice('ui.home_wave', (w) => w?.fetching ?? false);
  const hideListened = useSlice('settings.core', (s) => s?.soundwaveHideListened ?? false);
  const hideLiked = useSlice('settings.core', (s) => s?.soundwaveHideLiked ?? false);

  const openVibe = useCallback(() => {
    void rpc('library.search_prefs', { mode: 'vibe' }).catch(() => {});
    navigate('/search');
  }, []);

  return (
    <div data-ui="wave-settings" role="group" aria-label={t('homeWaveSettings')} className="ws-box">
      <div className="ws-head">
        <span className="ws-round" aria-hidden="true">
          <SlidersIcon size={13} />
        </span>
        <span className="ws-title">{t('homeWaveSettings')}</span>
        <button
          type="button"
          disabled={fetching}
          title={t('homeRefresh')}
          aria-label={t('homeRefresh')}
          onClick={() => void rpc('ui.home_refresh_wave').catch(() => {})}
          className={fetching ? 'ws-round ws-round--btn is-spin' : 'ws-round ws-round--btn'}
        >
          <RefreshIcon size={12} />
        </button>
      </div>
      <div className="ws-chips">
        <Chip
          toggle
          active={hideListened}
          icon={<ClockIcon size={12} />}
          label={t('homeHideListened')}
          onClick={() =>
            void rpc('settings.patch', { soundwaveHideListened: !hideListened }).catch(() => {})
          }
        />
        <Chip
          toggle
          active={hideLiked}
          icon={<HeartIcon size={12} filled={hideLiked} />}
          label={t('homeHideLiked')}
          onClick={() =>
            void rpc('settings.patch', { soundwaveHideLiked: !hideLiked }).catch(() => {})
          }
        />
        <GenreFilter />
        <LanguageFilter />
        <Chip
          dataUi="vibe-search"
          icon={<AudioLinesIcon size={12} />}
          label={t('homeVibe')}
          title={t('homeVibeHint')}
          onClick={openVibe}
        />
      </div>
    </div>
  );
});
