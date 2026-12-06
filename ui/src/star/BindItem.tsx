import { memo, useState } from 'react';
import type { PayBindView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { bindLinkedKey, bindLinkKey, bindRemoveYesKey } from './format';
import { StarBtn, StarRow } from './StarPrimitives';
import { MethodBadge } from './StarWidgets';

export const BindItem = memo(function BindItem({
  bind,
  used,
  removing,
  onRemove,
  onLink,
}: {
  bind: PayBindView;
  used: boolean;
  removing: boolean;
  onRemove: () => void;
  onLink?: () => void;
}) {
  const t = useT();
  const [asking, setAsking] = useState(false);
  const badge = <MethodBadge kind={bind.method} linked={bind.state !== 'none'} />;

  if (bind.state === 'none') {
    if (!bind.can_link || !onLink) return null;
    return (
      <StarRow data-ui="star-bind" icon={badge} title={t(bindLinkKey(bind.method))}>
        <StarBtn size="sm" onClick={onLink}>
          {t('spBindLink')}
        </StarBtn>
      </StarRow>
    );
  }

  const rebind = bind.state === 'rebind';
  const subKey =
    asking && bind.flow === 'qr'
      ? 'spBindSbpCancelInBank'
      : rebind
        ? 'spBindRebind'
        : used
          ? 'spBindLinkedSub'
          : 'spBindLinkedIdle';

  return (
    <StarRow
      data-ui="star-bind"
      icon={badge}
      title={t(bindLinkedKey(bind.method))}
      tone={rebind && !asking ? 'bad' : 'plain'}
      sub={t(subKey)}
    >
      {asking && !removing && (
        <StarBtn size="sm" tone="quiet" onClick={() => setAsking(false)}>
          {t('spBindKeep')}
        </StarBtn>
      )}
      {rebind && bind.can_link && onLink && !asking && (
        <StarBtn size="sm" tone="primary" onClick={onLink}>
          {t('spBindRelink')}
        </StarBtn>
      )}
      <StarBtn
        size="sm"
        tone={asking ? 'bad' : 'quiet'}
        disabled={removing}
        onClick={() => (asking ? onRemove() : setAsking(true))}
      >
        {asking ? t(bindRemoveYesKey(bind.method)) : t('spBindRemove')}
      </StarBtn>
    </StarRow>
  );
});
