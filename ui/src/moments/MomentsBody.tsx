import { memo } from 'react';
import { rpc } from '../core';
import type { MomentsView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Empty, MomentsIcon, RefreshIcon, Skeleton, UserIcon } from '../ui';
import { MomentsStage } from './MomentsStage';

export const MomentsBody = memo(function MomentsBody({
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
  const t = useT();

  return (
    <div className="mo-body">
      {!data || data.status === 'loading' ? (
        <div className="mo-loading">
          <Skeleton className="mo-loading__art" radius={28} />
          <div className="mo-loading__copy">
            <Skeleton width="84%" height={36} radius={12} />
            <Skeleton width="44%" height={18} radius={8} />
            <Skeleton width="100%" height={64} radius={12} />
            <Skeleton width={196} height={44} radius={999} />
          </div>
        </div>
      ) : data.status === 'logged_out' ? (
        <div data-ui="moments-empty" className="mo-empty">
          <Empty
            icon={<UserIcon size={26} />}
            title={t('moSignInTitle')}
            actionLabel={t('signIn')}
            onAction={() =>
              void rpc('login.start', { plain: false, sealed_only: false }).catch(() => {})
            }
          />
        </div>
      ) : data.status === 'error' ? (
        <div data-ui="moments-empty" className="mo-empty">
          <Empty
            icon={<MomentsIcon size={26} />}
            title={t('moErrorTitle')}
            actionLabel={t('retry')}
            actionIcon={<RefreshIcon size={14} />}
            onAction={onReload}
          />
        </div>
      ) : data.status === 'empty' || !data.current ? (
        <div data-ui="moments-empty" className="mo-empty">
          <Empty
            icon={<MomentsIcon size={26} />}
            title={t('moWaitingTitle')}
            hint={t('moWaitingDesc')}
            actionLabel={t('retry')}
            actionIcon={<RefreshIcon size={14} />}
            onAction={onReload}
          />
        </div>
      ) : (
        <MomentsStage
          current={data.current}
          next={data.next}
          rail={data.rail}
          direction={data.direction}
          canPrev={data.can_prev}
          canNext={data.can_next}
          onStep={onStep}
          onToggle={onToggle}
        />
      )}
    </div>
  );
});
