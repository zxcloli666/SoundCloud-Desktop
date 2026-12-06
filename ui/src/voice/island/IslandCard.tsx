import { memo, type ReactNode } from 'react';
import type { VoiceErrorCode, VoiceIslandUiView } from '../../core/gen/rpc';
import { AskView } from './AskView';
import { ChatView } from './ChatView';
import { DoneView } from './DoneView';
import { DownloadView } from './DownloadView';
import { ListeningView } from './ListeningView';
import { ErrorView, FailedView, NotFoundView } from './NoticeViews';
import { SpeakingView } from './SpeakingView';

export interface IslandHandlers {
  onClose: () => void;
  onStop: () => void;
  onUndo: (id: string) => void;
  onPick: (choice: 'first' | 'second') => void;
  onFind: (query: string) => void;
  onFix: (code: VoiceErrorCode) => void;
  onOpenSettings: () => void;
}

function Body({
  island,
  handlers,
}: {
  island: VoiceIslandUiView;
  handlers: IslandHandlers;
}): ReactNode {
  const { view } = island;
  switch (view.kind) {
    case 'listening':
      return (
        <ListeningView
          source={view.source}
          thinking={false}
          input={island.input}
          onStop={handlers.onStop}
          onClose={handlers.onClose}
        />
      );
    case 'thinking':
      return (
        <ListeningView
          source="button"
          thinking
          input={island.input}
          onStop={handlers.onStop}
          onClose={handlers.onClose}
        />
      );
    case 'speaking':
      return <SpeakingView voiceId={island.voiceId} onClose={handlers.onClose} />;
    case 'asking':
      return (
        <AskView
          heard={view.heard}
          first={view.first}
          second={view.second}
          onPick={handlers.onPick}
          onClose={handlers.onClose}
        />
      );
    case 'done':
      return (
        <DoneView
          heard={view.heard}
          items={view.items}
          voiceId={island.voiceId}
          speaking={island.speaking}
          undoId={island.undoId}
          undoMs={island.undoMs}
          mac={island.mac}
          held={island.held}
          onUndo={() => island.undoId && handlers.onUndo(island.undoId)}
        />
      );
    case 'not_found':
      return (
        <NotFoundView heard={view.heard} onFind={handlers.onFind} onClose={handlers.onClose} />
      );
    case 'failed':
      return <FailedView display={view.display} onClose={handlers.onClose} />;
    case 'error':
      return (
        <ErrorView
          code={view.code}
          gender={island.voiceGender}
          fix={island.fix}
          onFix={handlers.onFix}
          onClose={handlers.onClose}
        />
      );
    case 'chat':
      return (
        <ChatView
          heard={view.heard}
          phase={view.phase}
          voiceId={island.voiceId}
          speaking={island.speaking}
          coming={island.coming}
          following={island.following}
          talking={island.talking}
          input={island.input}
          undoId={island.undoId}
          voiceLost={view.voice_lost}
          failure={island.chatFailure}
          onUndo={() => island.undoId && handlers.onUndo(island.undoId)}
          onClose={handlers.onClose}
        />
      );
    case 'hidden':
      return island.download ? (
        <DownloadView summary={island.download} onOpenSettings={handlers.onOpenSettings} />
      ) : null;
  }
}

export const IslandCard = memo(function IslandCard({
  island,
  handlers,
}: {
  island: VoiceIslandUiView;
  handlers: IslandHandlers;
}) {
  const { view } = island;
  const chatting = view.kind === 'chat' && view.phase === 'live';
  const live = view.kind === 'listening' || view.kind === 'thinking' || chatting;
  const wide = view.kind === 'asking' || view.kind === 'chat';
  const state = view.kind === 'hidden' && island.download ? 'download' : view.kind;

  return (
    <div
      data-ui="voice-island"
      data-state={state}
      role="status"
      aria-live="polite"
      className={wide ? 'vx-island is-wide' : 'vx-island'}
    >
      <div
        aria-hidden="true"
        className={live ? 'vx-island__hairline is-live' : 'vx-island__hairline'}
      />
      <div key={state} className="vx-island__body">
        <Body island={island} handlers={handlers} />
      </div>
    </div>
  );
});
