import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { Button } from '../ui';
import './MenuHeader.css';

type UpdateSummary = {
  ready: boolean;
  version: string;
  selfUpdate: boolean;
};

function sameUpdate(a: UpdateSummary | null, b: UpdateSummary | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.ready === b.ready && a.version === b.version && a.selfUpdate === b.selfUpdate;
}

export const MenuHeader = memo(function MenuHeader({ appVersion }: { appVersion: string }) {
  const t = useT();
  const iconVersion = useSlice('app_icon.state', (s) => s?.version ?? 0);
  const offline = useSlice('api.hosts', (h) => h?.offline ?? false);
  const loggedIn = useSlice('auth.session', (s) => s?.loggedIn ?? true);
  const update = useSlice(
    'updater.status',
    (u): UpdateSummary | null => {
      if (!u?.release?.version) return null;
      const name = u.phase.name;
      if (name !== 'available' && name !== 'ready' && name !== 'manual') return null;
      return {
        ready: name === 'ready' || name === 'available',
        version: u.release.version,
        selfUpdate: u.info.selfUpdate,
      };
    },
    sameUpdate,
  );

  const openApp = () => {
    void rpc('tray.show_window').catch(() => {});
    void rpc('tray.hide_menu').catch(() => {});
  };

  const onAction = () => {
    if (!loggedIn) {
      openApp();
      return;
    }
    if (update) {
      if (update.ready && update.selfUpdate) {
        void rpc('updater.install').catch(() => {});
      } else {
        void rpc('tray.open_route', { route: 'settings' }).catch(() => {});
      }
      void rpc('tray.hide_menu').catch(() => {});
      return;
    }
    openApp();
  };

  return (
    <header className="tm-header" data-ui="tray-menu-header">
      <button type="button" className="tm-brand" data-menu-focus="1" onClick={openApp}>
        <img
          className="tm-app-icon"
          src={`/m/app_icon/current.png?v=${iconVersion}`}
          alt={t('appName')}
          width={30}
          height={30}
        />
        <span className="tm-brand-text">
          <span className="tm-app-name">{t('appName')}</span>
          <span className="tm-app-sub">
            {offline ? (
              <>
                <span className="tm-offline-dot" aria-hidden="true" />
                <span>{t('offline')}</span>
              </>
            ) : (
              <span>{appVersion ? `v${appVersion}` : ''}</span>
            )}
          </span>
        </span>
      </button>
      {!loggedIn ? (
        <Button variant="primary" size="sm" pill data-menu-focus="1" onClick={onAction}>
          {t('signIn')}
        </Button>
      ) : update ? (
        <Button variant="update" size="sm" pill data-menu-focus="1" onClick={onAction}>
          {t('updateVersion', { version: update.version })}
        </Button>
      ) : (
        <Button variant="default" size="sm" pill data-menu-focus="1" onClick={onAction}>
          {t('open')}
        </Button>
      )}
    </header>
  );
});
