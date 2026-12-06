import { memo } from 'react';
import { useSlice } from '../core';
import type { WaitKind } from '../core/gen/rpc';
import { LoaderIcon } from '../ui';
import { PriorityLane } from './PriorityLane';
import { SHAPE_OF, type WaitScope } from './scope';
import { useLongWait } from './useLongWait';
import { WaitCard } from './WaitCard';
import { WaitSkeleton } from './WaitSkeleton';

function WaitLine({ note }: { note: string }) {
  return (
    <div className="sw-wait-line">
      <LoaderIcon size={14} className="sw-spin" />
      <span>{note}</span>
    </div>
  );
}

export const SyncWait = memo(function SyncWait({
  kind,
  scope,
  since,
  longAt,
  note,
}: {
  kind: WaitKind;
  scope: WaitScope;
  since: number | null;
  longAt: number | null;
  note: string;
}) {
  const premium = useSlice('auth.session', (s) => s?.premium ?? false);
  const { long, from } = useLongWait(since, longAt);
  const shape = SHAPE_OF[scope];

  if (!long) {
    return (
      <div data-ui="sync-wait" data-stage="calm" data-kind={kind} className="sw-calm">
        <WaitLine note={note} />
        <WaitSkeleton shape={shape} />
      </div>
    );
  }

  if (premium) {
    return (
      <div data-ui="sync-wait" data-stage="priority" data-kind={kind} className="sw-prio-wrap">
        <WaitLine note={note} />
        <PriorityLane shape={shape} />
      </div>
    );
  }

  return <WaitCard kind={kind} scope={scope} since={from} note={note} />;
});
