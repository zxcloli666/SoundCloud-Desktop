import { memo } from 'react';
import type { MomentsView } from '../core/gen/rpc';
import { MomentsBackdrop } from './MomentsBackdrop';
import { MomentsBody } from './MomentsBody';
import { MomentsTopBar } from './MomentsChrome';

export const DesktopMomentsPage = memo(function DesktopMomentsPage({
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
      <MomentsTopBar />
      <MomentsBody data={data} onStep={onStep} onToggle={onToggle} onReload={onReload} />
    </div>
  );
});
