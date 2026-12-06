import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { CloseAction, Language, StartupPage } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { BellIcon, GlobeIcon, PowerIcon, Switch } from '../../ui';
import {
  LockedToggle,
  PremiumBadge,
  SettingsButton,
  SettingsCard,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';

const LANGUAGES: ReadonlyArray<{ id: Language; label: string }> = [
  { id: 'en', label: 'EN' },
  { id: 'ru', label: 'RU' },
  { id: 'tr', label: 'TR' },
  { id: 'ko', label: 'KO' },
  { id: 'pt', label: 'PT' },
  { id: 'es', label: 'ES' },
  { id: 'fr', label: 'FR' },
];

const REQUEST_LANG_URL = 'https://github.com/zxcloli666/SoundCloud-Desktop/issues/new';

export const LanguageCard = memo(function LanguageCard() {
  const t = useT();
  const language = useSlice('settings.core', (s) => s?.language ?? 'en');
  return (
    <SettingsCard
      title={t('stLanguage')}
      icon={<GlobeIcon size={17} />}
      action={
        <SettingsButton
          tone="quiet"
          label="GitHub"
          onClick={() => void rpc('opener.open_url', { url: REQUEST_LANG_URL }).catch(() => {})}
        />
      }
    >
      <SettingsRow title={t('stLanguage')} stacked>
        <SettingsSegmented
          value={language}
          options={LANGUAGES}
          className="set-lang"
          onChange={(next) => void rpc('settings.patch', { language: next }).catch(() => {})}
        />
      </SettingsRow>
    </SettingsCard>
  );
});

const StartupPageRow = memo(function StartupPageRow() {
  const t = useT();
  const page = useSlice('settings.desktop', (s) => s?.startupPage ?? 'home');
  const options: ReadonlyArray<{ id: StartupPage; label: string }> = [
    { id: 'home', label: t('stStartupHome') },
    { id: 'search', label: t('stStartupSearch') },
    { id: 'library', label: t('stStartupLibrary') },
    { id: 'settings', label: t('stStartupSettings') },
  ];
  return (
    <SettingsRow title={t('stStartup')}>
      <SettingsSegmented
        value={page}
        options={options}
        onChange={(next) =>
          void rpc('settings.desktop_patch', { startupPage: next }).catch(() => {})
        }
      />
    </SettingsRow>
  );
});

const AutostartRows = memo(function AutostartRows() {
  const t = useT();
  const enabled = useSlice('autostart.state', (s) => s?.enabled ?? false);
  const startMinimized = useSlice('autostart.state', (s) => s?.startMinimized ?? false);
  const trayAvailable = useSlice('autostart.state', (s) => s?.trayAvailable ?? true);

  return (
    <>
      <SettingsRow title={t('stAutostart')} desc={t('stAutostartDesc')}>
        <Switch
          checked={enabled}
          label={t('stAutostart')}
          onChange={(next) =>
            void rpc('autostart.set_enabled', { enabled: next, reason: 'settings' }).catch(() => {})
          }
        />
      </SettingsRow>
      {enabled && trayAvailable && (
        <SettingsRow title={t('stAutostartMin')} desc={t('stAutostartMinDesc')}>
          <Switch
            checked={startMinimized}
            label={t('stAutostartMin')}
            onChange={(next) =>
              void rpc('autostart.set_minimized', { startMinimized: next }).catch(() => {})
            }
          />
        </SettingsRow>
      )}
    </>
  );
});

export const StartupCard = memo(function StartupCard() {
  const t = useT();
  return (
    <SettingsCard title={t('stStartup')} icon={<PowerIcon size={17} />}>
      <StartupPageRow />
      <AutostartRows />
    </SettingsCard>
  );
});

export const CloseButtonCard = memo(function CloseButtonCard() {
  const t = useT();
  const closeAction = useSlice('settings.desktop', (s) => s?.closeAction ?? 'tray');
  const trayAvailable = useSlice('tray.status', (s) => s?.available ?? true);
  const options: ReadonlyArray<{ id: CloseAction; label: string; disabled?: boolean }> = [
    { id: 'tray', label: t('stCloseTray'), disabled: !trayAvailable },
    { id: 'quit', label: t('stCloseQuit') },
  ];
  return (
    <SettingsCard title={t('stCloseButton')} icon={<PowerIcon size={17} />}>
      <SettingsRow title={t('stCloseButton')}>
        <SettingsSegmented
          value={trayAvailable ? closeAction : 'quit'}
          options={options}
          onChange={(next) =>
            void rpc('settings.desktop_patch', { closeAction: next }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});

const ErrorToastsRow = memo(function ErrorToastsRow() {
  const t = useT();
  const checked = useSlice('settings.core', (s) => s?.showErrorToasts ?? true);
  return (
    <SettingsRow title={t('stShowErrorToasts')} desc={t('stShowErrorToastsDesc')}>
      <Switch
        checked={checked}
        label={t('stShowErrorToasts')}
        onChange={(next) => void rpc('settings.patch', { showErrorToasts: next }).catch(() => {})}
      />
    </SettingsRow>
  );
});

const ReleaseNotifsRow = memo(function ReleaseNotifsRow() {
  const t = useT();
  const checked = useSlice('settings.core', (s) => s?.releaseNotifications ?? true);
  const isPremium = useSlice('auth.session', (s) => s?.premium ?? false);
  return (
    <SettingsRow
      title={
        <span className="set-inline-row">
          <span>{t('stReleaseNotifs')}</span>
          {!isPremium && <PremiumBadge />}
        </span>
      }
      desc={t('stReleaseNotifsDesc')}
    >
      {isPremium ? (
        <Switch
          checked={checked}
          label={t('stReleaseNotifs')}
          onChange={(next) =>
            void rpc('settings.patch', { releaseNotifications: next }).catch(() => {})
          }
        />
      ) : (
        <LockedToggle />
      )}
    </SettingsRow>
  );
});

export const NotificationsCard = memo(function NotificationsCard() {
  const t = useT();
  return (
    <SettingsCard title={t('stNotifications')} icon={<BellIcon size={17} />}>
      <ErrorToastsRow />
      <ReleaseNotifsRow />
    </SettingsCard>
  );
});
