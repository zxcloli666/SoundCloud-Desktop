import { memo } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import { Link } from '../router';
import { SafeImg, SettingsIcon } from '../ui';
import { GlobalSearch } from './GlobalSearch';
import './MobileHeader.css';

export const MobileHeader = memo(function MobileHeader() {
  const t = useT();
  const iconVersion = useSlice('app_icon.state', (s) => s?.version ?? 0);

  return (
    <header data-ui="mobile-header" className="m-header">
      <Link to="/home" className="m-header__brand" aria-label="SoundCloud">
        <SafeImg
          src={`/m/app_icon/current?v=${iconVersion}`}
          alt="SoundCloud"
          draggable={false}
          className="m-header__img"
          fallback={<span className="m-header__img" aria-hidden="true" />}
        />
      </Link>
      <div className="m-header__search">
        <GlobalSearch />
      </div>
      <Link
        to="/settings"
        data-ui="mobile-settings"
        className="m-header__btn"
        aria-label={t('settings')}
        title={t('settings')}
      >
        <SettingsIcon size={18} />
      </Link>
    </header>
  );
});
