import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { CloseAction, Language, StartupPage } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import {
  AlertCircleIcon,
  BellIcon,
  CloseIcon,
  GlobeIcon,
  HomeIcon,
  OpenExternalIcon,
  Switch,
} from '../../ui';
import {
  LockedToggle,
  PremiumBadge,
  SettingsBlock,
  SettingsCard,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';

const LANGUAGES: ReadonlyArray<{ id: Language; label: string }> = [
  { id: 'en', label: 'English' },
  { id: 'ru', label: 'Русский' },
  { id: 'tr', label: 'Türkçe' },
  { id: 'ko', label: '한국어' },
  { id: 'pt', label: 'Português' },
  { id: 'es', label: 'Español' },
  { id: 'fr', label: 'Français' },
  { id: 'uk', label: 'Українська' },
  { id: 'de', label: 'Deutsch' },
  { id: 'ar', label: 'العربية' },
];

const REQUEST_LANG_URL = 'https://github.com/zxcloli666/SoundCloud-Desktop/issues/new';

export const LanguageCard = memo(function LanguageCard() {
  const t = useT();
  const language = useSlice('settings.core', (s) => s?.language ?? 'en');
  return (
    <SettingsCard title={t('stLanguage')} icon={<GlobeIcon size={17} />}>
      <SettingsBlock className="set-lang-block">
        <SettingsSegmented
          value={language}
          options={LANGUAGES}
          className="set-lang"
          onChange={(next) => void rpc('settings.patch', { language: next }).catch(() => {})}
        />
        <button
          type="button"
          className="set-lang-req"
          onClick={() => void rpc('opener.open_url', { url: REQUEST_LANG_URL }).catch(() => {})}
        >
          <OpenExternalIcon size={12} />
          <span className="set-truncate">{t('stLanguageRequest')}</span>
        </button>
      </SettingsBlock>
    </SettingsCard>
  );
});

const AutostartRows = memo(function AutostartRows() {
  const t = useT();
  const enabled = useSlice('autostart.state', (s) => s?.enabled ?? false);
  const startMinimized = useSlice('autostart.state', (s) => s?.startMinimized ?? false);
  const trayAvailable = useSlice('autostart.state', (s) => s?.trayAvailable ?? true);
  const saving = useSlice('ui.settings_actions', (a) => a?.autostartSaving ?? false);

  const toggleEnabled = (next: boolean) => {
    if (saving) return;
    void rpc('ui.settings_set_autostart', {
      enabled: next,
      reason: t('stAutostartPortalReason'),
    }).catch(() => {});
  };

  const toggleMinimized = (next: boolean) => {
    if (saving) return;
    void rpc('ui.settings_set_autostart_minimized', { startMinimized: next }).catch(() => {});
  };

  return (
    <>
      <SettingsRow title={t('stAutostart')} desc={t('stAutostartDesc')}>
        <Switch
          checked={enabled}
          disabled={saving}
          label={t('stAutostart')}
          onChange={toggleEnabled}
        />
      </SettingsRow>
      <SettingsRow title={t('stAutostartMin')} desc={t('stAutostartMinDesc')}>
        <Switch
          checked={startMinimized && trayAvailable}
          disabled={saving || !enabled || !trayAvailable}
          label={t('stAutostartMin')}
          onChange={toggleMinimized}
        />
      </SettingsRow>
      {enabled && !trayAvailable && (
        <div className="set-notice">
          <span className="set-notice__icon">
            <AlertCircleIcon size={15} />
          </span>
          <span>{t('stAutostartNoTray')}</span>
        </div>
      )}
    </>
  );
});

export const StartupCard = memo(function StartupCard() {
  const t = useT();
  const page = useSlice('settings.desktop', (s) => s?.startupPage ?? 'home');
  const options: ReadonlyArray<{ id: StartupPage; label: string }> = [
    { id: 'home', label: t('stStartupHome') },
    { id: 'search', label: t('stStartupSearch') },
    { id: 'library', label: t('stStartupLibrary') },
    { id: 'settings', label: t('stStartupSettings') },
  ];
  return (
    <SettingsCard
      title={t('stStartup')}
      desc={t('stStartupPageDesc')}
      icon={<HomeIcon size={17} />}
      action={
        <SettingsSegmented
          value={page}
          options={options}
          onChange={(next) =>
            void rpc('settings.desktop_patch', { startupPage: next }).catch(() => {})
          }
        />
      }
    >
      <AutostartRows />
    </SettingsCard>
  );
});

export const CloseButtonCard = memo(function CloseButtonCard() {
  const t = useT();
  const closeAction = useSlice('settings.desktop', (s) => s?.closeAction ?? 'tray');
  const trayAvailable = useSlice('tray.status', (s) => s?.available ?? true);
  const active: CloseAction = trayAvailable ? closeAction : 'quit';
  const options: ReadonlyArray<{ id: CloseAction; label: string; disabled?: boolean }> = [
    { id: 'tray', label: t('stCloseTray'), disabled: !trayAvailable },
    { id: 'quit', label: t('stCloseQuit') },
  ];
  return (
    <SettingsCard
      title={t('stCloseButton')}
      desc={t('stCloseButtonDesc')}
      info={
        trayAvailable
          ? active === 'tray'
            ? t('stCloseTrayHint')
            : t('stCloseQuitHint')
          : undefined
      }
      icon={<CloseIcon size={17} />}
      action={
        <SettingsSegmented
          value={active}
          options={options}
          onChange={(next) =>
            void rpc('settings.desktop_patch', { closeAction: next }).catch(() => {})
          }
        />
      }
    >
      {!trayAvailable && (
        <div className="set-notice">
          <span className="set-notice__icon">
            <AlertCircleIcon size={15} />
          </span>
          <span>{t('stCloseNoTray')}</span>
        </div>
      )}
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

const ShareActivityRow = memo(function ShareActivityRow() {
  const checked = useSlice('settings.desktop', (s) => s?.shareListeningActivity ?? true);
  return (
    <SettingsRow
      title="Показывать мою активность"
      desc="Другие пользователи видят, что вы сейчас слушаете, в блоке «Сейчас слушают»"
    >
      <Switch
        checked={checked}
        label="Показывать мою активность"
        onChange={(next) =>
          void rpc('settings.desktop_patch', { shareListeningActivity: next })
            .then(() => rpc('ui.home_refresh_activity'))
            .catch(() => {})
        }
      />
    </SettingsRow>
  );
});

export const NotificationsCard = memo(function NotificationsCard() {
  const t = useT();
  return (
    <SettingsCard title={t('stNotifications')} icon={<BellIcon size={17} />}>
      <ErrorToastsRow />
      <ReleaseNotifsRow />
      <ShareActivityRow />
    </SettingsCard>
  );
});
