import {
  type MouseEvent,
  memo,
  type PointerEvent,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from 'react';
import { useT } from '../../i18n';
import { CloseIcon } from '../../ui';
import { CosmosStarTooltip } from './CosmosStarTooltip';
import type { CosmosHover, CosmosTuning } from './cosmosPhysics';
import type { CosmosAnchor, CosmosCluster, CosmosStar } from './types';
import { useCosmosRunner } from './useCosmosRunner';
import './CosmosCanvas.css';

type CosmosCanvasProps = {
  stars: ReadonlyArray<CosmosStar>;
  clusters: ReadonlyArray<CosmosCluster>;
  avoidAnchors: ReadonlyArray<CosmosAnchor>;
  selectedCluster: number | null;
  tuning: CosmosTuning;
  canSeedStar: (star: CosmosStar) => boolean;
  canAvoidStar: (star: CosmosStar) => boolean;
  onPlayStar: (star: CosmosStar) => void;
  onSeedStar: (star: CosmosStar) => void;
  onAvoidStar: (star: CosmosStar) => void;
  onToggleCluster: (clusterId: number) => void;
};

export const CosmosCanvas = memo(function CosmosCanvas({
  stars,
  clusters,
  avoidAnchors,
  selectedCluster,
  tuning,
  canSeedStar,
  canAvoidStar,
  onPlayStar,
  onSeedStar,
  onAvoidStar,
  onToggleCluster,
}: CosmosCanvasProps) {
  const t = useT();
  const wrapRef = useRef<HTMLDivElement | null>(null);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const leaveTimerRef = useRef<number | null>(null);
  const [hover, setHover] = useState<CosmosHover | null>(null);
  const [pointerActive, setPointerActive] = useState(false);

  const { simRef, sizeRef, wake } = useCosmosRunner({
    wrapRef,
    canvasRef,
    stars,
    clusters,
    avoidAnchors,
    selectedCluster,
    tuning,
  });

  const cancelLeave = useCallback(() => {
    if (leaveTimerRef.current !== null) {
      window.clearTimeout(leaveTimerRef.current);
      leaveTimerRef.current = null;
    }
  }, []);

  useEffect(() => cancelLeave, [cancelLeave]);

  const scheduleClearHover = useCallback(() => {
    cancelLeave();
    leaveTimerRef.current = window.setTimeout(() => {
      leaveTimerRef.current = null;
      simRef.current?.clearHover();
      setHover(null);
      setPointerActive(false);
      wake();
    }, 180);
  }, [cancelLeave, simRef, wake]);

  const onPointerMove = useCallback(
    (event: PointerEvent<HTMLCanvasElement>) => {
      const canvas = canvasRef.current;
      const sim = simRef.current;
      if (!canvas || !sim) return;
      const rect = canvas.getBoundingClientRect();
      const px = event.clientX - rect.left;
      const py = event.clientY - rect.top;
      const hit = sim.hitTest(px, py);
      if (hit) {
        cancelLeave();
        setHover((prev) => (prev?.star.id === hit.star.id ? prev : hit));
        setPointerActive(true);
      } else {
        const clusterHit = sim.hitTestCluster(px, py);
        setPointerActive(Boolean(clusterHit));
        if (hover) scheduleClearHover();
      }
      wake();
    },
    [cancelLeave, hover, scheduleClearHover, simRef, wake],
  );

  const onClick = useCallback(
    (event: MouseEvent<HTMLCanvasElement>) => {
      const canvas = canvasRef.current;
      const sim = simRef.current;
      if (!canvas || !sim) return;
      const rect = canvas.getBoundingClientRect();
      const px = event.clientX - rect.left;
      const py = event.clientY - rect.top;
      const hit = sim.hitTest(px, py);
      if (hit) {
        onPlayStar(hit.star);
        return;
      }
      const clusterHit = sim.hitTestCluster(px, py);
      if (clusterHit) onToggleCluster(clusterHit.id);
    },
    [onPlayStar, onToggleCluster, simRef],
  );

  const onContextMenu = useCallback(
    (event: MouseEvent<HTMLCanvasElement>) => {
      const canvas = canvasRef.current;
      const sim = simRef.current;
      if (!canvas || !sim) return;
      event.preventDefault();
      const rect = canvas.getBoundingClientRect();
      const hit = sim.hitTest(event.clientX - rect.left, event.clientY - rect.top);
      if (hit) onAvoidStar(hit.star);
    },
    [onAvoidStar, simRef],
  );

  const activeCluster = useMemo(() => {
    if (selectedCluster === null) return null;
    return (
      clusters.find((c) => c.id === selectedCluster) ?? {
        id: selectedCluster,
        label: t('waveClusterBadge', { num: selectedCluster + 1 }),
      }
    );
  }, [clusters, selectedCluster, t]);

  return (
    <div
      ref={wrapRef}
      data-ui="cosmos-canvas"
      className={tuning.loading ? 'wc-cosmos is-loading' : 'wc-cosmos'}
    >
      <canvas
        ref={canvasRef}
        className={pointerActive ? 'wc-cosmos__canvas is-pointer' : 'wc-cosmos__canvas'}
        onPointerMove={onPointerMove}
        onPointerLeave={scheduleClearHover}
        onClick={onClick}
        onContextMenu={onContextMenu}
      />

      <div className="wc-cosmos__bottom">
        <div className="wc-cosmos__legend" aria-hidden="true">
          <span className="wc-cosmos__legend-item">
            <span className="wc-cosmos__dot wc-cosmos__dot--fam" />
            {t('waveStarFamiliar')}
          </span>
          <span className="wc-cosmos__legend-item">
            <span className="wc-cosmos__dot wc-cosmos__dot--new" />
            {t('waveStarNew')}
          </span>
          {avoidAnchors.length > 0 && (
            <span className="wc-cosmos__legend-item">
              <span className="wc-cosmos__dot wc-cosmos__dot--avoid" />
              {t('waveLegendAvoid')}
            </span>
          )}
        </div>

        {activeCluster && (
          <button
            type="button"
            className="wc-cosmos__cluster-chip"
            onClick={() => onToggleCluster(activeCluster.id)}
          >
            <span className="wc-cosmos__cluster-name">{activeCluster.label}</span>
            <CloseIcon size={10} />
          </button>
        )}
      </div>

      {tuning.loading && <span className="wc-cosmos__pulse" aria-hidden="true" />}

      {hover && (
        <CosmosStarTooltip
          hover={hover}
          canvasWidth={sizeRef.current.width}
          canvasHeight={sizeRef.current.height}
          canSeed={canSeedStar(hover.star)}
          canAvoid={canAvoidStar(hover.star)}
          onEnter={cancelLeave}
          onLeave={scheduleClearHover}
          onPlay={onPlayStar}
          onSeed={onSeedStar}
          onAvoid={onAvoidStar}
        />
      )}
    </div>
  );
});
