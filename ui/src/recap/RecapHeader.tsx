import { memo, useRef, useState } from 'react';
import { rpc } from '../core';
import type { RecapMode } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  CheckIcon,
  ChevronDownIcon,
  IconButton,
  Menu,
  MenuItem,
  Segmented,
  VolumeIcon,
} from '../ui';

export const RecapHeader = memo(function RecapHeader({
  year,
  availableYears,
  mode,
  muted,
  hasData,
}: {
  year: number | null;
  availableYears: number[];
  mode: RecapMode;
  muted: boolean;
  hasData: boolean;
}) {
  const t = useT();
  const [menuOpen, setMenuOpen] = useState(false);
  const yearBtnRef = useRef<HTMLButtonElement | null>(null);
  const canPickYear = availableYears.length > 1;

  const modeOptions: Array<{ value: RecapMode; label: string }> = [
    { value: 'story', label: t('recapModeStory') },
    { value: 'explorer', label: t('recapModeExplorer') },
    { value: 'studio', label: t('recapModeStudio') },
  ];

  const showYearPicker = canPickYear && year !== null;

  return (
    <header className="rc-head" data-ui="recap-header">
      <div className="rc-head__left">
        {showYearPicker && (
          <>
            <button
              ref={yearBtnRef}
              type="button"
              className="rc-year-pill is-interactive"
              aria-label={String(year)}
              aria-expanded={menuOpen}
              onClick={() => setMenuOpen((v) => !v)}
            >
              <span className="rc-year-pill__label">{year}</span>
              <ChevronDownIcon size={13} />
            </button>
            <Menu
              open={menuOpen}
              anchorRef={yearBtnRef}
              side="bottom"
              align="start"
              width={156}
              onClose={() => setMenuOpen(false)}
            >
              {availableYears.map((y) => (
                <MenuItem
                  key={y}
                  label={String(y)}
                  active={y === year}
                  right={y === year ? <CheckIcon size={12} /> : undefined}
                  onClick={() => {
                    setMenuOpen(false);
                    void rpc('ui.recap_select_year', { year: y }).catch(() => {});
                  }}
                />
              ))}
            </Menu>
          </>
        )}
      </div>

      <div className="rc-head__center">
        {hasData && (
          <Segmented
            value={mode}
            options={modeOptions}
            onChange={(next) => void rpc('ui.recap_set_mode', { mode: next }).catch(() => {})}
            ariaLabel={t('navRecap')}
          />
        )}
      </div>

      <div className="rc-head__right">
        {hasData && mode !== 'studio' && (
          <IconButton
            icon={<VolumeIcon size={16} level={muted ? 0 : 70} />}
            aria-label={muted ? t('recapSoundOff') : t('recapSoundOn')}
            title={muted ? t('recapSoundOff') : t('recapSoundOn')}
            variant="ghost"
            size="sm"
            active={!muted}
            onClick={() => void rpc('ui.recap_set_muted', { muted: !muted }).catch(() => {})}
          />
        )}
      </div>
    </header>
  );
});
