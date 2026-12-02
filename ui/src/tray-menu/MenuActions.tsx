import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { MiniPlayerIcon, QuitIcon, Row, SettingsIcon } from '../ui';
import './MenuActions.css';

export const MenuActions = memo(function MenuActions() {
  const t = useT();
  const popoverOpen = useSlice('tray.status', (s) => s?.popoverOpen ?? false);

  const toggleMini = () => {
    void rpc('tray.toggle_popover').catch(() => {});
    void rpc('tray.hide_menu').catch(() => {});
  };

  const openSettings = () => {
    void rpc('tray.open_route', { route: 'settings' }).catch(() => {});
    void rpc('tray.hide_menu').catch(() => {});
  };

  const quit = () => {
    void rpc('tray.quit').catch(() => {});
  };

  return (
    <>
      <div className="tm-sep" />
      <div className="tm-actions" data-ui="tray-menu-actions">
        <Row
          icon={<MiniPlayerIcon size={14} />}
          label={t('miniPlayer')}
          dot={popoverOpen}
          data-menu-focus="1"
          onClick={toggleMini}
        />
        <Row
          icon={<SettingsIcon size={14} />}
          label={t('settings')}
          data-menu-focus="1"
          onClick={openSettings}
        />
        <div className="tm-sep" />
        <Row icon={<QuitIcon size={14} />} label={t('quit')} data-menu-focus="1" onClick={quit} />
      </div>
    </>
  );
});
