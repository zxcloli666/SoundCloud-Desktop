import { memo } from 'react';
import type { PhoneAccount } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Avatar } from '../ui';

export const AccountChip = memo(function AccountChip({
  account,
}: {
  account: PhoneAccount | null;
}) {
  const t = useT();
  if (!account) {
    return (
      <div
        data-ui="mobile-link-account"
        aria-hidden="true"
        className="ml-account ml-account--skel"
      />
    );
  }
  return (
    <div data-ui="mobile-link-account" className="ml-account">
      <Avatar src={account.avatar_url} alt={account.username} size={32} />
      <div className="ml-account__meta">
        <p className="ml-account__kicker">{t('mlAccount')}</p>
        <p className="ml-account__name">{account.username}</p>
      </div>
    </div>
  );
});
