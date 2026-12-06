import { memo } from 'react';
import { ProfileScope } from '../core/profile';
import { MobileLinkDialog } from './MobileLinkDialog';
import { MobileLinkIsland } from './MobileLinkIsland';

export const MobileLinkHost = memo(function MobileLinkHost() {
  return (
    <ProfileScope id="mobile-link">
      <MobileLinkIsland />
      <MobileLinkDialog />
    </ProfileScope>
  );
});
