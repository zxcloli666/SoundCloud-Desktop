import { memo } from 'react';
import { Skeleton } from '../ui';
import type { WaitShape } from './scope';

const ROWS = [
  { title: '46%', artist: '24%', fade: 1 },
  { title: '34%', artist: '30%', fade: 0.78 },
  { title: '52%', artist: '20%', fade: 0.56 },
  { title: '40%', artist: '28%', fade: 0.36 },
  { title: '30%', artist: '18%', fade: 0.2 },
];

const TILES = [1, 0.8, 0.62, 0.46, 0.34, 0.24, 0.16, 0.1];

export const WaitSkeleton = memo(function WaitSkeleton({ shape }: { shape: WaitShape }) {
  if (shape === 'rows') {
    return (
      <div className="sw-skel-rows">
        {ROWS.map((row, i) => (
          <div key={i} className="sw-skel-row" style={{ opacity: row.fade }}>
            <Skeleton width={44} height={44} radius={10} />
            <div className="sw-skel-row__text">
              <Skeleton width={row.title} height={12} radius={999} />
              <Skeleton width={row.artist} height={10} radius={999} />
            </div>
            <Skeleton width={36} height={10} radius={999} />
          </div>
        ))}
      </div>
    );
  }

  const covers = shape === 'covers';
  return (
    <div className={covers ? 'sw-skel-grid is-covers' : 'sw-skel-grid is-avatars'}>
      {TILES.map((fade, i) => (
        <div key={i} className="sw-skel-tile" style={{ opacity: fade }}>
          {covers ? (
            <Skeleton width="100%" height={150} radius={12} />
          ) : (
            <Skeleton width={96} height={96} radius={999} />
          )}
          <Skeleton width={covers ? '75%' : '66%'} height={12} radius={999} />
          <Skeleton width={covers ? '50%' : '33%'} height={10} radius={999} />
        </div>
      ))}
    </div>
  );
});
