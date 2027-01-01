import { memo } from 'react';
import { ProfileScope } from '../core/profile';
import { HomeBlocks, HomeFrame, type HomeGroup } from './HomeFrame';
import { MobileHomeLibrary } from './MobileHomeLibrary';

export const MobileHomePage = memo(function MobileHomePage({ groups }: { groups: HomeGroup[] }) {
  return (
    <HomeFrame>
      <HomeBlocks groups={groups} />
      <ProfileScope id="home-library">
        <MobileHomeLibrary />
      </ProfileScope>
    </HomeFrame>
  );
});
