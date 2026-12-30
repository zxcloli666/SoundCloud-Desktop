import { memo } from 'react';
import type { MomentsView } from '../core/gen/rpc';
import { MomentsBackdrop } from './MomentsBackdrop';
import { MomentsBody } from './MomentsBody';
import { MomentsFilters } from './MomentsChrome';

export const MobileMomentsPage = memo(function MobileMomentsPage({
  data,
  onStep,
  onToggle,
  onReload,
}: {
  data: MomentsView | undefined;
  onStep: (delta: -1 | 1) => void;
  onToggle: () => void;
  onReload: () => void;
}) {
  return (
    <div data-ui="moments" className="mo-page">
      <MomentsBackdrop />
      <MomentsBody data={data} onStep={onStep} onToggle={onToggle} onReload={onReload} />
      <div data-ui="moments-filters" className="mo-filters" data-no-drag="">
        <MomentsFilters />
      </div>
    </div>
  );
});
