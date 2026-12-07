import { memo } from 'react';
import { rpc } from '../../core';
import { useT } from '../../i18n';
import { PaletteIcon } from '../../ui';
import { SettingsButton } from '../primitives';

export const ThemeOverrideRow = memo(function ThemeOverrideRow({ label }: { label: string }) {
  const t = useT();
  return (
    <div className="ap-override">
      <span className="ap-override__icon">
        <PaletteIcon size={14} />
      </span>
      <span className="ap-override__text">{label}</span>
      <SettingsButton
        label={t('apThemesDisable')}
        onClick={() => void rpc('themes.set_enabled', { enabled: false }).catch(() => {})}
      />
    </div>
  );
});
