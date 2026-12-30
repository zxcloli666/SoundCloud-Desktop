import type { ReactNode } from 'react';
import { useCapabilities } from '../core';
import { ProfileScope } from '../core/profile';
import type { MessageKey } from '../i18n';
import {
  BracesIcon,
  ChatsIcon,
  DatabaseIcon,
  FilmIcon,
  GlobeIcon,
  HeadphonesIcon,
  InfoCircleIcon,
  LinkChainIcon,
  MicIcon,
  SlidersIcon,
  SparklesIcon,
  UserIcon,
  WifiIcon,
} from '../ui';
import { AboutSection } from './about/AboutSection';
import { AccountSection } from './account/AccountSection';
import { IntegrationsTab } from './advanced/IntegrationsTab';
import { NetworkTab } from './advanced/NetworkTab';
import { StorageTab } from './advanced/StorageTab';
import { CustomCssTab } from './advanced/VideoAndCssTabs';
import { VideoTab } from './advanced/VideoTab';
import { LayoutCard } from './appearance/LayoutCard';
import {
  AppIconCard,
  CoverColorsCard,
  FontCard,
  MiniPlayerCard,
  PerformanceCard,
  PlayerSeekStyleCard,
  UiScaleCard,
} from './appearance/LookCards';
import { MobileUiCard } from './appearance/MobileUiCard';
import { ThemeCard } from './appearance/ThemeCards';
import { ThemesCard } from './appearance/ThemeCatalogCard';
import { WallpaperCard } from './appearance/WallpaperCard';
import { AudioSection } from './audio/AudioSection';
import { ChatsSection } from './chats/ChatsSection';
import { DesktopOnly } from './DesktopOnly';
import { BlockedArtistsCard, HiddenKeywordsCard } from './general/FiltersCards';
import {
  CloseButtonCard,
  LanguageCard,
  NotificationsCard,
  StartupCard,
} from './general/GeneralCards';
import { HotkeysCard } from './general/HotkeysCard';
import { VoiceSection } from './voice/VoiceSection';

export type SettingsCategoryId =
  | 'general'
  | 'appearance'
  | 'audio'
  | 'voice'
  | 'chats'
  | 'account'
  | 'advanced'
  | 'about';

export type SettingsPageSpec = {
  id: string;
  labelKey: MessageKey;
  icon: ReactNode;
  Body: () => ReactNode;
};

type CategoryHead = {
  id: SettingsCategoryId;
  labelKey: MessageKey;
  summaryKey: MessageKey;
  icon: ReactNode;
  rare?: boolean;
};

export type SettingsCategory = CategoryHead &
  ({ Body: () => ReactNode } | { pages: SettingsPageSpec[] });

const ICON = 17;

const GeneralSection = () => {
  const caps = useCapabilities();
  return (
    <>
      <LanguageCard />
      <DesktopOnly>
        {caps.autostart && <StartupCard />}
        {caps.tray && <CloseButtonCard />}
        {caps.hotkeys && <HotkeysCard />}
      </DesktopOnly>
      <NotificationsCard />
      <BlockedArtistsCard />
      <HiddenKeywordsCard />
    </>
  );
};

const AppearanceSection = () => {
  const caps = useCapabilities();
  return (
    <>
      <ProfileScope id="appearance-theme">
        <ThemeCard />
      </ProfileScope>
      <ProfileScope id="appearance-catalog">
        <ThemesCard />
      </ProfileScope>
      {caps.wallpaper && (
        <ProfileScope id="appearance-wallpaper">
          <WallpaperCard />
        </ProfileScope>
      )}
      <DesktopOnly>
        {caps.desktop_layout && (
          <ProfileScope id="appearance-app-icon">
            <AppIconCard />
          </ProfileScope>
        )}
      </DesktopOnly>
      <ProfileScope id="appearance-font">
        <FontCard />
      </ProfileScope>
      <DesktopOnly>
        {caps.desktop_layout && (
          <ProfileScope id="appearance-scale">
            <UiScaleCard />
          </ProfileScope>
        )}
      </DesktopOnly>
      <ProfileScope id="appearance-cover-colors">
        <CoverColorsCard />
      </ProfileScope>
      <ProfileScope id="appearance-seek-style">
        <PlayerSeekStyleCard />
      </ProfileScope>
      <DesktopOnly>
        {caps.desktop_layout && (
          <ProfileScope id="appearance-layout">
            <LayoutCard />
          </ProfileScope>
        )}
        <ProfileScope id="appearance-mobile">
          <MobileUiCard />
        </ProfileScope>
        {caps.miniplayer && (
          <ProfileScope id="appearance-mini-player">
            <MiniPlayerCard />
          </ProfileScope>
        )}
      </DesktopOnly>
      <ProfileScope id="appearance-performance">
        <PerformanceCard />
      </ProfileScope>
    </>
  );
};

export const SETTINGS_CATEGORIES: SettingsCategory[] = [
  {
    id: 'general',
    labelKey: 'stCatGeneral',
    summaryKey: 'stSumGeneral',
    icon: <GlobeIcon size={ICON} />,
    Body: GeneralSection,
  },
  {
    id: 'appearance',
    labelKey: 'stCatAppearance',
    summaryKey: 'stSumAppearance',
    icon: <SparklesIcon size={ICON} />,
    Body: AppearanceSection,
  },
  {
    id: 'audio',
    labelKey: 'stCatAudio',
    summaryKey: 'stSumAudio',
    icon: <HeadphonesIcon size={ICON} />,
    Body: () => <AudioSection />,
  },
  {
    id: 'voice',
    labelKey: 'stCatVoice',
    summaryKey: 'stSumVoice',
    icon: <MicIcon size={ICON} />,
    Body: () => <VoiceSection />,
  },
  {
    id: 'chats',
    labelKey: 'stCatChats',
    summaryKey: 'stSumChats',
    icon: <ChatsIcon size={ICON} />,
    Body: () => <ChatsSection />,
  },
  {
    id: 'account',
    labelKey: 'stCatAccount',
    summaryKey: 'stSumAccount',
    icon: <UserIcon size={ICON} />,
    Body: () => <AccountSection />,
  },
  {
    id: 'advanced',
    labelKey: 'stCatAdvanced',
    summaryKey: 'stSumAdvanced',
    icon: <SlidersIcon size={ICON} />,
    rare: true,
    pages: [
      {
        id: 'network',
        labelKey: 'stTabNetwork',
        icon: <WifiIcon size={15} />,
        Body: () => <NetworkTab />,
      },
      {
        id: 'integrations',
        labelKey: 'stTabIntegrations',
        icon: <LinkChainIcon size={15} />,
        Body: () => <IntegrationsTab />,
      },
      {
        id: 'storage',
        labelKey: 'stTabStorage',
        icon: <DatabaseIcon size={15} />,
        Body: () => <StorageTab />,
      },
      {
        id: 'video',
        labelKey: 'stTabVideo',
        icon: <FilmIcon size={15} />,
        Body: () => <VideoTab />,
      },
      {
        id: 'css',
        labelKey: 'stTabCss',
        icon: <BracesIcon size={15} />,
        Body: () => <CustomCssTab />,
      },
    ],
  },
  {
    id: 'about',
    labelKey: 'stCatAbout',
    summaryKey: 'stSumAbout',
    icon: <InfoCircleIcon size={ICON} />,
    rare: true,
    Body: () => <AboutSection />,
  },
];

export function pagesOf(category: SettingsCategory): SettingsPageSpec[] {
  return 'pages' in category ? category.pages : [category];
}

export function findPlace(
  categories: SettingsCategory[],
  id: string | undefined,
): { category: SettingsCategory; page: SettingsPageSpec } | null {
  for (const category of categories) {
    if (category.id === id) {
      const first = pagesOf(category)[0];
      if (first) return { category, page: first };
    }
    const page = pagesOf(category).find((item) => item.id === id);
    if (page) return { category, page };
  }
  return null;
}

export function pageIcon(id: string): ReactNode {
  return findPlace(SETTINGS_CATEGORIES, id)?.page.icon ?? <SlidersIcon size={15} />;
}
