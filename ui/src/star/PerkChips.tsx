import { memo, type ReactNode } from 'react';
import { type MessageKey, useT } from '../i18n';
import {
  ActivityIcon,
  AudioLinesIcon,
  BellIcon,
  DatabaseIcon,
  GlobeIcon,
  HeartIcon,
  ListMusicIcon,
  MusicNoteIcon,
  RefreshIcon,
  SparklesIcon,
  StarIcon,
  WaveIcon,
} from '../ui';
import { FlameIcon } from './StarIcons';

type PerkSpec = {
  id: string;
  title: MessageKey;
  tag: MessageKey;
  icon: ReactNode;
};

const PERKS: ReadonlyArray<PerkSpec> = [
  {
    id: 'effects',
    title: 'spPerkEffectsTitle',
    tag: 'spPerkEffectsTag',
    icon: <WaveIcon size={11} />,
  },
  {
    id: 'releases',
    title: 'spPerkReleasesTitle',
    tag: 'spPerkReleasesTag',
    icon: <BellIcon size={11} />,
  },
  {
    id: 'importSync',
    title: 'spPerkImportSyncTitle',
    tag: 'spPerkImportSyncTag',
    icon: <ListMusicIcon size={11} />,
  },
  {
    id: 'streak',
    title: 'spPerkStreakTitle',
    tag: 'spPerkStreakTag',
    icon: <FlameIcon size={11} />,
  },
  {
    id: 'goPlus',
    title: 'spPerkGoPlusTitle',
    tag: 'spPerkGoPlusTag',
    icon: <MusicNoteIcon size={11} />,
  },
  {
    id: 'server',
    title: 'spPerkServerTitle',
    tag: 'spPerkServerTag',
    icon: <DatabaseIcon size={11} />,
  },
  { id: 'sync', title: 'spPerkSyncTitle', tag: 'spPerkSyncTag', icon: <RefreshIcon size={11} /> },
  { id: 'uq', title: 'spPerkUqTitle', tag: 'spPerkUqTag', icon: <AudioLinesIcon size={11} /> },
  {
    id: 'whitelist',
    title: 'spPerkWhitelistTitle',
    tag: 'spPerkWhitelistTag',
    icon: <GlobeIcon size={11} />,
  },
  {
    id: 'soundwave',
    title: 'spPerkSoundwaveTitle',
    tag: 'spPerkSoundwaveTag',
    icon: <SparklesIcon size={11} />,
  },
  {
    id: 'superlikes',
    title: 'spPerkSuperlikesTitle',
    tag: 'spPerkSuperlikesTag',
    icon: <StarIcon size={11} filled />,
  },
  {
    id: 'activity',
    title: 'spPerkActivityTitle',
    tag: 'spPerkActivityTag',
    icon: <ActivityIcon size={11} />,
  },
  {
    id: 'support',
    title: 'spPerkSupportTitle',
    tag: 'spPerkSupportTag',
    icon: <HeartIcon size={11} filled />,
  },
];

export const PerkChips = memo(function PerkChips({
  lit = false,
  center = false,
}: {
  lit?: boolean;
  center?: boolean;
}) {
  const t = useT();
  return (
    <div data-ui="star-perks" className={center ? 'sp-perks is-center' : 'sp-perks'}>
      {PERKS.map((perk) => (
        <span key={perk.id} title={t(perk.tag)} className="sp-perk-chip">
          <span className={lit ? 'sp-perk-chip__icon is-lit' : 'sp-perk-chip__icon'}>
            {perk.icon}
          </span>
          {t(perk.title)}
        </span>
      ))}
    </div>
  );
});
