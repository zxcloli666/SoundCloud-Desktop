import { memo } from 'react';
import { SessionRecoveryModal } from '../auth/SessionRecoveryModal';
import { ChatHosts } from '../chat/ChatHosts';
import { useCapabilities, useMobileUi } from '../core';
import { ProfileScope } from '../core/profile';
import { HostStatusBanner, HostStatusModal } from '../host-status';
import { ImportHost } from '../import';
import { LyricsPanel, LyricsSyncDialog } from '../lyrics';
import { TrackContextMenuHost } from '../menu/TrackContextMenuHost';
import { MobileLinkHost } from '../mobile-link';
import { NetCheckModal } from '../net-check';
import { NewsToast, OpenerOfferModal } from '../news';
import { DropImportOverlay } from '../offline/local/DropImportOverlay';
import { LayoutContextMenuHost } from '../player/LayoutContextMenu';
import { PlaylistPickerModal } from '../playlist';
import { RecognizeModal } from '../recognize';
import { SelectionBar } from '../selection';
import { SoundCloudMergeDialog } from '../settings/account/SoundCloudMergeDialog';
import { SoundConsole } from '../sound/SoundConsole';
import { StarMomentsHost } from '../star-moments';
import { SuperlikeLimitHost } from '../superlike';
import { MobileSyncBanner } from '../sync';
import { TogetherHost } from '../together/TogetherPopover';
import { CoverLightboxHost } from '../ui';
import { UpdateChecker } from '../update';
import { UploadTrackDialog } from '../upload';
import { VoiceHost } from '../voice/VoiceHost';
import { ClosePromptModal, KeybindingsModal, QueueDrawer, ThemeTryBar } from './ShellHosts';

export const DeferredShellHosts = memo(function DeferredShellHosts({
  loggedInShell,
  authenticated,
}: {
  loggedInShell: boolean;
  authenticated: boolean;
}) {
  const caps = useCapabilities();
  const mobile = useMobileUi();
  return (
    <>
      {loggedInShell && mobile && caps.chats && <ChatHosts />}
      {loggedInShell && (
        <>
          <ProfileScope id="lyrics-panel">
            <LyricsPanel />
          </ProfileScope>
          <LyricsSyncDialog />
          <ProfileScope id="queue-drawer">
            <QueueDrawer />
          </ProfileScope>
          <SelectionBar />
          <TrackContextMenuHost />
          <CoverLightboxHost />
          {caps.desktop_layout && (
            <ProfileScope id="layout-context-menu">
              <LayoutContextMenuHost />
            </ProfileScope>
          )}
          <ThemeTryBar />
          {caps.hotkeys && <KeybindingsModal />}
          <PlaylistPickerModal />
          <ProfileScope id="superlike-limit">
            <SuperlikeLimitHost />
          </ProfileScope>
          <SoundConsole />
          {caps.rooms && <TogetherHost />}
          {caps.voice && <VoiceHost />}
          {caps.recognize && (
            <ProfileScope id="recognize-modal">
              <RecognizeModal />
            </ProfileScope>
          )}
          <MobileLinkHost />
          {caps.mobile_sync && <MobileSyncBanner />}
          <DropImportOverlay />
          {caps.payments && (
            <ProfileScope id="star-moments">
              <StarMomentsHost />
            </ProfileScope>
          )}
          <ImportHost />
          <UploadTrackDialog />
          <SoundCloudMergeDialog />
          {authenticated && <NewsToast />}
        </>
      )}
      {caps.tray && <ClosePromptModal />}
      <OpenerOfferModal />
      <SessionRecoveryModal />
      {caps.updater && <UpdateChecker />}
      <HostStatusModal />
      <ProfileScope id="host-banner">
        <HostStatusBanner />
      </ProfileScope>
      <NetCheckModal />
    </>
  );
});

export default DeferredShellHosts;
