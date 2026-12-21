import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { SettingsRow } from '../settings/primitives';
import { Switch } from '../ui';

export const GoPlusUqRow = memo(function GoPlusUqRow() {
  const t = useT();
  const allowed = useSlice('link.mobile', (s) => s?.uq === 'allowed');
  const uqOptIn = useSlice('link.mobile', (s) => s?.uq_opt_in ?? false);
  const busy = useSlice('link.mobile', (s) => s?.busy ?? false);

  if (!allowed) return null;

  return (
    <SettingsRow title={t('mlUqTitle')} desc={t('mlUqDesc')}>
      <Switch
        checked={uqOptIn}
        disabled={busy}
        label={t('mlUqTitle')}
        onChange={(next) => void rpc('link.mobile_set_uq', { opt_in: next }).catch(() => {})}
      />
    </SettingsRow>
  );
});
