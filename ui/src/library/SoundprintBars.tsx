import { memo, useCallback } from 'react';
import { rpc } from '../core';
import type { GenreShare } from '../core/gen/rpc';
import { useT } from '../i18n';
import { AudioLinesIcon } from '../ui';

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
