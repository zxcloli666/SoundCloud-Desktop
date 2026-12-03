import { memo, useMemo } from 'react';
import { rpc, useSlice } from '../core';
import type { StreamQuality } from '../core/gen/rpc';
import { useT } from '../i18n';
import { QualityIcon, Segmented, type SegmentedOption } from '../ui';
import './MenuQuality.css';

export const MenuQuality = memo(function MenuQuality() {
  const t = useT();
  const loggedIn = useSlice('auth.session', (s) => s?.loggedIn ?? true);
  const quality = useSlice('settings.core', (s) => s?.streamQuality ?? 'auto');
  const uqAllowed = useSlice('link.mobile', (m) => m?.uq === 'allowed');

  const options = useMemo<ReadonlyArray<SegmentedOption<StreamQuality>>>(() => {
    const list: SegmentedOption<StreamQuality>[] = [
      { value: 'auto', label: t('qualityAuto') },
      { value: 'sq', label: 'SQ' },
      { value: 'hq', label: 'HQ' },
    ];
    if (uqAllowed) list.push({ value: 'uq', label: 'UQ' });
    return list;
  }, [t, uqAllowed]);

  if (!loggedIn) return null;

  const active: StreamQuality = quality === 'uq' && !uqAllowed ? 'hq' : quality;

  return (
    <div className="tm-quality-row" data-ui="tray-menu-quality">
      <span className="tm-quality-label">
        <span className="tm-row-ic">
          <QualityIcon size={14} />
        </span>
        <span>{t('quality')}</span>
      </span>
      <Segmented
        options={options}
        value={active}
        ariaLabel={t('quality')}
        onChange={(next) => void rpc('settings.patch', { streamQuality: next }).catch(() => {})}
      />
    </div>
  );
});
