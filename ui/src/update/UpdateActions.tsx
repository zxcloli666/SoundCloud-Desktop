import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { ManualUpdate as ManualData, UpdateError } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { RotateCcwIcon } from '../ui';
import { InstallProgress } from './InstallProgress';
import { ManualUpdate } from './ManualUpdate';

type PhaseSummary = {
  name: string;
  stalled: boolean;
  errorKind: UpdateError | null;
};

function sameSummary(a: PhaseSummary, b: PhaseSummary): boolean {
  return a.name === b.name && a.stalled === b.stalled && a.errorKind === b.errorKind;
}

export const UpdateActions = memo(function UpdateActions({
  manual,
  onDismiss,
}: {
  manual: ManualData;
  onDismiss: () => void;
}) {
  const t = useT();
  const os = useSlice('updater.status', (u) => u?.info.os ?? '');
  const selfUpdate = useSlice('updater.status', (u) => u?.info.self_update ?? false);
  const phase = useSlice(
    'updater.status',
    (u): PhaseSummary => {
      const p = u?.phase;
      if (!p) return { name: 'idle', stalled: false, errorKind: null };
      return {
        name: p.name,
        stalled: p.name === 'downloading' ? p.stalled : false,
        errorKind: p.name === 'error' ? p.kind : null,
      };
    },
    sameSummary,
  );

  if (
    phase.name === 'downloading' ||
    phase.name === 'verifying' ||
    phase.name === 'installing' ||
    phase.name === 'ready'
  ) {
    return (
      <>
        <ProfileScope id="update-progress">
          <InstallProgress />
        </ProfileScope>
        {phase.stalled && phase.name === 'downloading' && (
          <ManualUpdate manual={manual} notice="stalled" onDismiss={onDismiss} />
        )}
      </>
    );
  }

  if (!selfUpdate || phase.name === 'manual' || phase.name === 'error') {
    return <ManualUpdate manual={manual} errorKind={phase.errorKind} onDismiss={onDismiss} />;
  }

  return (
    <div className="up-pad">
      <p className="up-hint">{t(os === 'windows' ? 'upAutoHintWindows' : 'upAutoHint')}</p>
      <div className="up-row">
        <button type="button" onClick={onDismiss} className="up-btn-later">
          {t('upLater')}
        </button>
        <button
          type="button"
          onClick={() => void rpc('updater.install').catch(() => {})}
          className="up-btn-go"
        >
          <RotateCcwIcon size={13} />
          {t('upInstallRestart')}
        </button>
      </div>
    </div>
  );
});
