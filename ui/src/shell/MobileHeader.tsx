import { memo } from 'react';
import { useSlice } from '../core';
import { Link, usePathname } from '../router';
import { SafeImg } from '../ui';
import { GlobalSearch } from './GlobalSearch';
import './MobileHeader.css';

export const MobileHeader = memo(function MobileHeader() {
  const iconVersion = useSlice('app_icon.state', (s) => s?.version ?? 0);
  const pathname = usePathname();
  const hideSearch = /^\/recap\/?$/.test(pathname);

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
      {!hideSearch && (
        <div className="m-header__search">
          <GlobalSearch />
        </div>
      )}
    </header>
  );
});
