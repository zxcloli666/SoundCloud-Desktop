import { memo } from 'react';
import { setMobileUi, useMobileUi } from '../../core';
import { useT } from '../../i18n';
import { SmartphoneIcon, Switch } from '../../ui';
import { SettingsCard, SettingsRow } from '../primitives';

export const MobileUiCard = memo(function MobileUiCard() {
  const t = useT();
  const mobile = useMobileUi();

  return (
    <SettingsCard
      title={t('stMobileTitle')}
      desc={t('stMobileDesc')}
      icon={<SmartphoneIcon size={17} />}
    >
      <SettingsRow title={t('stMobileToggle')} desc={t('stMobileToggleDesc')}>
        <Switch checked={mobile} label={t('stMobileToggle')} onChange={setMobileUi} />
      </SettingsRow>
    </SettingsCard>
  );
});
