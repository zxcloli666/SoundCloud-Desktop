import { memo, type ReactNode } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import { ChatsIcon, MonitorSmartphoneIcon } from '../ui';
import { KeychainCard } from './KeychainCard';
import { ListSkeleton } from './ListEmpty';
import { ReloginCard } from './ReloginCard';
import { SignInLimitCard } from './SignInLimitCard';

function GateNote({ icon, text }: { icon: ReactNode; text: string }) {
  return (
    <div className="ch-empty" style={{ padding: 0, flex: 'none' }}>
      <div className="ch-empty__ico">{icon}</div>
      <p className="ch-empty__text">{text}</p>
    </div>
  );
}

export const ChatGate = memo(function ChatGate({
  children,
  loading = <ListSkeleton />,
}: {
  children: ReactNode;
  loading?: ReactNode;
}) {
  const t = useT();
  const gate = useSlice('ui.chat_shell', (s) => s?.gate ?? 'loading');
  const phase = useSlice('ui.chat_shell', (s) => s?.phase ?? 'off');
  const limit = useSlice('ui.chat_shell', (s) => s?.device_limit ?? null);

  if (gate === 'keychain') {
    return (
      <div className="ch-gate-center">
        <KeychainCard
          reason={phase === 'keychain_unavailable' ? 'keychain_unavailable' : 'keychain_denied'}
        />
      </div>
    );
  }
  if (gate === 'relogin') {
    return (
      <div className="ch-gate-center">
        <ReloginCard reason={phase === 'bound_other' ? 'bound_other' : 'unbound'} />
      </div>
    );
  }
  if (gate === 'revoked') {
    return (
      <div className="ch-gate-center">
        <GateNote icon={<MonitorSmartphoneIcon size={22} />} text={t('chGateRevoked')} />
        <ReloginCard reason="unbound" />
      </div>
    );
  }
  if (gate === 'off') {
    return (
      <div className="ch-gate-center">
        <GateNote icon={<ChatsIcon size={22} />} text={t('chGateOff')} />
      </div>
    );
  }
  if (gate === 'limit' && limit !== null) {
    return (
      <div className="ch-gate-center">
        <SignInLimitCard limit={limit} />
      </div>
    );
  }
  if (gate === 'loading') return <>{loading}</>;
  return <>{children}</>;
});
