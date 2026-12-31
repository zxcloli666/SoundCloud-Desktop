import { memo, type PointerEvent, useCallback, useEffect, useRef, useState } from 'react';
import { startVisibleRaf } from '../../core';
import { useT } from '../../i18n';
import { formatCount, imageProxyUrl, SafeImg, usePerfGates } from '../../ui';
import { type CosmosHover, CosmosSimulation, type CosmosTuning } from './cosmosPhysics';
import type { CosmosStar } from './types';
import './CosmosCanvas.css';

type CosmosCanvasProps = {
  stars: ReadonlyArray<CosmosStar>;
  tuning: CosmosTuning;
  onPlayStar: (star: CosmosStar) => void;
};

export const CosmosCanvas = memo(function CosmosCanvas({
  stars,
  tuning,
  onPlayStar,
}: CosmosCanvasProps) {
  const t = useT();
  const perf = usePerfGates();
  const staticMode = perf.reduced || perf.light;
  const wrapRef = useRef<HTMLDivElement | null>(null);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const simRef = useRef<CosmosSimulation | null>(null);
  const stopRafRef = useRef<(() => void) | null>(null);
  const sizeRef = useRef({ width: 320, height: 260 });
  const [hover, setHover] = useState<CosmosHover | null>(null);

  if (!simRef.current) simRef.current = new CosmosSimulation();

  const paintFrame = useCallback(
    (now: number) => {
      const canvas = canvasRef.current;
      const sim = simRef.current;
      if (!canvas || !sim) return;
      const ctx = canvas.getContext('2d');
      if (!ctx) return;
      sim.draw(ctx, now, staticMode);
    },
    [staticMode],
  );

  const wake = useCallback(() => {
    const sim = simRef.current;
    if (!sim) return;
    if (staticMode) {
      sim.snapToTargets();
      paintFrame(performance.now());
      return;
    }
    if (stopRafRef.current) return;
    let last = 0;
    const stop = startVisibleRaf(
      (now) => {
        const dt = last ? now - last : 16;
        last = now;
        const active = sim.step(dt);
        paintFrame(now);
        if (!active) {
          stop();
          if (stopRafRef.current === stop) stopRafRef.current = null;
        }
      },
      {
        onHide: () => {
          last = 0;
        },
      },
    );
    stopRafRef.current = stop;
  }, [paintFrame, staticMode]);

  useEffect(() => {
    return () => {
      stopRafRef.current?.();
      stopRafRef.current = null;
    };
  }, []);

  useEffect(() => {
    const wrap = wrapRef.current;
    const canvas = canvasRef.current;
    const sim = simRef.current;
    if (!wrap || !canvas || !sim) return;

    const resize = () => {
      const rect = wrap.getBoundingClientRect();
      const width = Math.max(200, Math.round(rect.width));
      const height = Math.max(200, Math.round(rect.height));
      const dpr = Math.min(2, window.devicePixelRatio || 1);
      sizeRef.current = { width, height };
      canvas.width = Math.round(width * dpr);
      canvas.height = Math.round(height * dpr);
      canvas.style.width = `${width}px`;
      canvas.style.height = `${height}px`;
      const ctx = canvas.getContext('2d');
      ctx?.setTransform(dpr, 0, 0, dpr, 0, 0);
      sim.setSize(width, height);
      sim.refreshPalette();
      paintFrame(performance.now());
      wake();
    };

    resize();
    const ro = new ResizeObserver(resize);
    ro.observe(wrap);

    const mo = new MutationObserver(() => {
      sim.refreshPalette();
      paintFrame(performance.now());
    });
    mo.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ['data-scheme', 'style'],
    });

    return () => {
      ro.disconnect();
      mo.disconnect();
    };
  }, [paintFrame, wake]);

  useEffect(() => {
    simRef.current?.setStars(stars);
    wake();
  }, [stars, wake]);

  useEffect(() => {
    simRef.current?.setTuning(tuning);
    wake();
  }, [tuning, wake]);

  const onPointerMove = useCallback(
    (event: PointerEvent<HTMLCanvasElement>) => {
      const canvas = canvasRef.current;
      const sim = simRef.current;
      if (!canvas || !sim) return;
      const rect = canvas.getBoundingClientRect();
      const hit = sim.hitTest(event.clientX - rect.left, event.clientY - rect.top);
      setHover((prev) => (prev?.star.id === hit?.star.id ? prev : hit));
      wake();
    },
    [wake],
  );

  const onPointerLeave = useCallback(() => {
    simRef.current?.clearHover();
    setHover(null);
    wake();
  }, [wake]);

  const onClick = useCallback(() => {
    if (hover) onPlayStar(hover.star);
  }, [hover, onPlayStar]);

  const tipLeft = hover ? Math.max(12, Math.min(sizeRef.current.width - 216, hover.x + 14)) : 0;
  const tipTop = hover ? Math.max(12, Math.min(sizeRef.current.height - 84, hover.y - 34)) : 0;
  const cover = hover ? imageProxyUrl(hover.star.artwork_url, 't200x200') : null;

  return (
    <div
      ref={wrapRef}
      data-ui="cosmos-canvas"
      className={tuning.loading ? 'wc-cosmos is-loading' : 'wc-cosmos'}
    >
      <canvas
        ref={canvasRef}
        className={hover ? 'wc-cosmos__canvas is-pointer' : 'wc-cosmos__canvas'}
        onPointerMove={onPointerMove}
        onPointerLeave={onPointerLeave}
        onClick={onClick}
      />

      <div className="wc-cosmos__legend" aria-hidden="true">
        <span className="wc-cosmos__legend-item">
          <span className="wc-cosmos__dot wc-cosmos__dot--fam" />
          {t('waveStarFamiliar')}
        </span>
        <span className="wc-cosmos__legend-item">
          <span className="wc-cosmos__dot wc-cosmos__dot--new" />
          {t('waveStarNew')}
        </span>
      </div>

      {tuning.loading && <span className="wc-cosmos__pulse" aria-hidden="true" />}

      {hover && (
        <div className="wc-cosmos__tip" style={{ left: tipLeft, top: tipTop }} role="tooltip">
          <span className="wc-cosmos__tip-art">
            <SafeImg src={cover} alt="" className="wc-cosmos__tip-img" />
          </span>
          <div className="wc-cosmos__tip-body">
            <div className="wc-cosmos__tip-title">{hover.star.title}</div>
            <div className="wc-cosmos__tip-sub">{hover.star.artist}</div>
            <div className="wc-cosmos__tip-meta">
              <span
                className={
                  hover.star.familiar ? 'wc-badge wc-badge--fam' : 'wc-badge wc-badge--new'
                }
              >
                {hover.star.familiar ? t('waveStarFamiliar') : t('waveStarNew')}
              </span>
              {hover.star.play_count > 0 && (
                <span className="wc-cosmos__tip-plays">{formatCount(hover.star.play_count)}</span>
              )}
              {hover.star.picked && (
                <span className="wc-cosmos__tip-hint">{t('waveStarClickPlay')}</span>
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
});
