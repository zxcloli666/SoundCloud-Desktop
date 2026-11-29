import { useMutation } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import { useMobileAccess } from '../../lib/mobile-actions';
import { uqAccess } from '../../lib/mobile-link/go-plus';
import { setUqOptIn } from '../../lib/mobile-uq';
import { Row, Toggle } from '../settings/primitives';

export function GoPlusUqRow() {
  const { t } = useTranslation();
  const access = uqAccess(useMobileAccess());
  const choose = useMutation({ mutationFn: setUqOptIn });

  if (typeof access === 'string') return null;
  const toggle = () => {
    if (!choose.isPending) choose.mutate(!access.uqOptIn);
  };

  return (
    <Row title={t('mobileLink.uq.title')} desc={t('mobileLink.uq.desc')}>
      <Toggle checked={access.uqOptIn} onChange={toggle} label={t('mobileLink.uq.title')} />
    </Row>
  );
}
