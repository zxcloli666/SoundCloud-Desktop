import { memo, useCallback, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { GenreShare } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { AudioLinesIcon, Avatar, ShuffleIcon } from '../ui';
import './SoundPrintMasthead.css';

function greetingKey(): MessageKey {
  const hour = new Date().getHours();
  if (hour < 5) return 'libGreetNight';
  if (hour < 12) return 'libGreetMorning';
  if (hour < 18) return 'libGreetDay';
  return 'libGreetEvening';
}

const SyncPill = memo(function SyncPill() {
  const t = useT();
  const phase = useSlice('library.sync', (s) => s?.phase ?? 'synced');
  const pending = useSlice('library.sync', (s) => s?.status?.pendingCount ?? 0);
  if (phase === 'synced') return null;

  const tone =
    phase === 'failed' || phase === 'dead' || phase === 'relogin'
      ? 'bad'
      : phase === 'delayed'
        ? 'warn'
        : 'calm';
  const text =
    phase === 'syncing' && pending > 0
      ? t('activitySyncLeft', { count: pending })
      : phase === 'syncing'
        ? t('activitySync')
        : t('activitySyncError');

  return (
    <span className={`lib-sync-pill is-${tone}`}>
      <span className="lib-sync-pill__dot" />
      {text}
    </span>
  );
});

export const SoundprintBars = memo(function SoundprintBars({
  spectrum,
  selected,
  onPick,
}: {
  spectrum: ReadonlyArray<GenreShare>;
  selected: string | null;
  onPick?: (genre: string | null) => void;
}) {
  const t = useT();
  const handlePick = useCallback(
    (genre: string | null) => {
      if (onPick) {
        onPick(genre);
      } else {
        void rpc('ui.library_set_genre', { genre }).catch(() => {});
      }
    },
    [onPick],
  );

  if (spectrum.length === 0) return null;
  const max = spectrum[0]?.share || 1;
  const hasSel = selected !== null;

  return (
    <div data-ui="soundprint" className="lib-sp">
      <div className="lib-sp__head">
        <span style={{ color: spectrum[0]?.color }}>
          <AudioLinesIcon size={13} />
        </span>
        <span className="lib-sp__label">{t('libSoundprint')}</span>
      </div>
      <div className="lib-sp__bars">
        {spectrum.map((item, idx) => {
          const height = 32 + (item.share / max) * 68;
          const active = selected === item.genre;
          const cls = ['lib-sp__bar', active && 'is-active', hasSel && !active && 'is-dim']
            .filter(Boolean)
            .join(' ');
          return (
            <button
              key={item.genre}
              type="button"
              aria-pressed={active}
              title={item.genre}
              onClick={() => handlePick(active ? null : item.genre)}
              className={cls}
              style={{ animationDelay: `${(idx * 0.06).toFixed(2)}s` }}
            >
              <span className="lib-sp__track">
                <span
                  className="lib-sp__fill"
                  style={{
                    height: `${height}%`,
                    background: `linear-gradient(180deg, ${item.color}, color-mix(in srgb, ${item.color} 14%, transparent))`,
                  }}
                />
              </span>
              <span className="lib-sp__name">{item.genre}</span>
              <span className="lib-sp__pct">{Math.round(item.share * 100)}%</span>
            </button>
          );
        })}
      </div>
    </div>
  );
});

export const SoundPrintMasthead = memo(function SoundPrintMasthead() {
  const t = useT();
  const username = useSlice('ui.library_layout', (l) => l?.username ?? '');
  const avatarRaw = useSlice('ui.library_layout', (l) => l?.avatarRaw ?? null);
  const sound = useSlice('ui.library_hub', (h) => h?.soundprint);
  const genre = useSlice('ui.library_hub', (h) => h?.genre ?? null);
  const [busy, setBusy] = useState(false);

  const playSound = useCallback(() => {
    setBusy(true);
    void rpc('ui.library_play_sound')
      .catch(() => {})
      .finally(() => setBusy(false));
  }, []);

  return (
    <section id="soundprint" className="lib-masthead">
      <div className="lib-masthead__top">
        <Avatar src={avatarRaw} alt={username} size={76} />
        <div data-ui="greeting" className="lib-masthead__greet">
          <p className="lib-masthead__eyebrow">{t('navLibrary')}</p>
          <h1 className="lib-masthead__title">{t(greetingKey(), { name: username })}</h1>
          <SyncPill />
        </div>
        <button type="button" disabled={busy} onClick={playSound} className="lib-masthead__cta">
          <ShuffleIcon size={17} />
          <span>{t('libPlayYourSound')}</span>
        </button>
      </div>
      {sound?.hasData && (
        <div className="lib-masthead__sp">
          <SoundprintBars spectrum={sound.spectrum} selected={genre} />
        </div>
      )}
    </section>
  );
});
