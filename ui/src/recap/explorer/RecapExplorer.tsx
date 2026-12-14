import { memo } from 'react';
import { rpc } from '../../core';
import type { RecapData, RecapExplorerTab } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { Chip } from '../../ui';
import type { PreviewTarget } from '../useRecapAudio';
import { RecapChartsTab } from './RecapChartsTab';
import { RecapGalaxyTab } from './RecapGalaxyCanvas';
import { RecapTimelineTab } from './RecapTimelineTab';
import './RecapExplorer.css';

export const RecapExplorer = memo(function RecapExplorer({
  data,
  tab,
  onPreview,
}: {
  data: RecapData;
  tab: RecapExplorerTab;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const selectTab = (next: RecapExplorerTab) => {
    void rpc('ui.recap_set_explorer_tab', { tab: next }).catch(() => {});
  };

  return (
    <div className="rc-explorer" data-ui="recap-explorer">
      <div className="rc-explorer__tabs" role="tablist">
        <Chip
          label={t('recapTabGalaxy')}
          active={tab === 'galaxy'}
          onClick={() => selectTab('galaxy')}
        />
        <Chip
          label={t('recapTabTimeline')}
          active={tab === 'timeline'}
          onClick={() => selectTab('timeline')}
        />
        <Chip
          label={t('recapTabCharts')}
          active={tab === 'charts'}
          onClick={() => selectTab('charts')}
        />
      </div>

      <div className="rc-explorer__body">
        {tab === 'galaxy' && <RecapGalaxyTab data={data} onPreview={onPreview} />}
        {tab === 'timeline' && <RecapTimelineTab data={data} onPreview={onPreview} />}
        {tab === 'charts' && <RecapChartsTab data={data} onPreview={onPreview} />}
      </div>
    </div>
  );
});
