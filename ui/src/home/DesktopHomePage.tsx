import { memo } from 'react';
import { HomeBlocks, HomeFrame, type HomeGroup } from './HomeFrame';

export const DesktopHomePage = memo(function DesktopHomePage({ groups }: { groups: HomeGroup[] }) {
  return (
    <HomeFrame>
      <HomeBlocks groups={groups} />
    </HomeFrame>
  );
});
