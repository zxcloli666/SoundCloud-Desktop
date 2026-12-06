import { memo, useState } from 'react';
import { useT } from '../i18n';
import { Button } from '../ui';

export const ImportSyncReconnect = memo(function ImportSyncReconnect({
  onSubmit,
}: {
  onSubmit: (token: string) => void;
}) {
  const t = useT();
  const [token, setToken] = useState('');

  return (
    <form
      className="imp-sync-reconn"
      onSubmit={(e) => {
        e.preventDefault();
        const trimmed = token.trim();
        if (!trimmed) return;
        setToken('');
        onSubmit(trimmed);
      }}
    >
      <input
        type="password"
        value={token}
        onChange={(e) => setToken(e.target.value)}
        placeholder={t('impTokenPlaceholder')}
        className="imp-sync-reconn__input"
      />
      <Button type="submit" variant="primary" size="xs" disabled={!token.trim()}>
        {t('impConnect')}
      </Button>
    </form>
  );
});
