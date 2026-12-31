import { type CSSProperties, memo, useCallback, useMemo, useRef, useState } from 'react';
import { usePageVisible, useVisibleRaf } from '../../core';
import { usePerfGates } from '../../ui';
import type { PointerField, PromoBoxTheme } from '../types';
import './StarBox3D.css';
import './StarBox3DLid.css';
import './StarBox3DThemes.css';

const BURST_PALETTES: Record<PromoBoxTheme, string[]> = {
  newyear: ['#fef08a', '#fbbf24', '#fb7185', '#ffffff', '#7dd3fc'],
  pink_y2k: ['#f9a8d4', '#fdf2f8', '#c084fc', '#fde047', '#ec4899'],
  noir_gold: ['#fef08a', '#f59e0b', '#ffffff', '#d97706', '#e7e5e4'],
  cyber: ['#22d3ee', '#ec4899', '#a78bfa', '#34d399', '#ffffff'],
};

function StarEmblemSvg() {
  return (
    <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
      <path d="M12 2.4l2.75 5.66 6.25.88-4.54 4.39 1.09 6.22L12 16.6l-5.55 2.95 1.09-6.22L3 8.94l6.25-.88L12 2.4z" />
    </svg>
  );
}

export const StarBox3D = memo(function StarBox3D({
  boxTheme = 'newyear',
  interactive = true,
  ariaLabel,
  pointerRef,
}: {
  boxTheme?: PromoBoxTheme;
  interactive?: boolean;
  ariaLabel: string;
  pointerRef: { current: PointerField };
}) {
  const stageRef = useRef<HTMLDivElement | null>(null);
  const visible = usePageVisible();
  const perf = usePerfGates();
  const [burstKey, setBurstKey] = useState(0);

  const springRef = useRef({
    rx: -15,
    ry: -24,
    lx: 34,
    ly: 24,
    sheen: 0.45,
    lidY: 0,
    lidVy: 0,
    scale: 1,
    scaleV: 0,
    lastTs: 0,
    elapsed: 0,
  });

  const animate = visible && perf.canvasAllowed;

  useVisibleRaf(
    animate,
    (now) => {
      const el = stageRef.current;
      if (!el) return;
      const s = springRef.current;
      const dt = s.lastTs === 0 ? 0.016 : Math.min(0.05, Math.max(0.001, (now - s.lastTs) / 1000));
      s.lastTs = now;
      s.elapsed += dt;

      const p = pointerRef.current;
      const idleY = Math.sin(s.elapsed * 1.65) * 4.5;
      const idleRy = Math.sin(s.elapsed * 0.72) * 3.2;

      let targetRx = -15;
      let targetRy = -24 + idleRy;
      let targetLx = 32 + Math.sin(s.elapsed * 0.9) * 10;
      let targetLy = 24;
      let targetSheen = 0.42;

      if (interactive && p.inside) {
        const gain = p.boxHover ? 1.4 : 0.82;
        targetRx = -15 - p.ny * 19 * gain;
        targetRy = -24 + p.nx * 30 * gain;
        targetLx = Math.max(6, Math.min(94, (p.nx + 0.5) * 100));
        targetLy = Math.max(6, Math.min(94, (p.ny + 0.5) * 100));
        targetSheen = p.boxHover ? 0.92 : 0.68;
      }

      const lerp = 1 - Math.exp(-7.5 * dt);
      s.rx += (targetRx - s.rx) * lerp;
      s.ry += (targetRy - s.ry) * lerp;
      s.lx += (targetLx - s.lx) * lerp;
      s.ly += (targetLy - s.ly) * lerp;
      s.sheen += (targetSheen - s.sheen) * lerp;

      const lidAcc = -165 * s.lidY - 14 * s.lidVy;
      s.lidVy += lidAcc * dt;
      s.lidY += s.lidVy * dt;

      const scaleAcc = -190 * (s.scale - 1) - 16 * s.scaleV;
      s.scaleV += scaleAcc * dt;
      s.scale += s.scaleV * dt;

      const shadowShiftX = (s.ry + 24) * -0.42;
      const shadowScale = 1 - idleY * 0.015;

      el.style.setProperty('--ps-rx', `${s.rx.toFixed(2)}deg`);
      el.style.setProperty('--ps-ry', `${s.ry.toFixed(2)}deg`);
      el.style.setProperty('--ps-fy', `${idleY.toFixed(2)}px`);
      el.style.setProperty('--ps-lx', `${s.lx.toFixed(1)}%`);
      el.style.setProperty('--ps-ly', `${s.ly.toFixed(1)}%`);
      el.style.setProperty('--ps-sheen', s.sheen.toFixed(3));
      el.style.setProperty('--ps-lid-y', `${Math.min(0, s.lidY).toFixed(2)}px`);
      el.style.setProperty('--ps-lid-rx', `${(Math.min(0, s.lidY) * -0.9).toFixed(2)}deg`);
      el.style.setProperty('--ps-scale', s.scale.toFixed(4));
      el.style.setProperty('--ps-sh-x', `${shadowShiftX.toFixed(2)}px`);
      el.style.setProperty('--ps-sh-s', shadowScale.toFixed(3));
    },
    {
      onShow: () => {
        springRef.current.lastTs = 0;
      },
    },
  );

  const triggerBurst = useCallback(() => {
    const s = springRef.current;
    s.lidVy = -260;
    s.scaleV = -1.65;
    setBurstKey((k) => k + 1);
  }, []);

  const sparks = useMemo(() => {
    if (burstKey <= 0 || perf.light || perf.reduced) return [];
    const palette = BURST_PALETTES[boxTheme] ?? BURST_PALETTES.newyear;
    return Array.from({ length: 26 }, (_, i) => {
      const angle = (Math.PI * 2 * i) / 26 + (i % 3) * 0.09;
      const dist = 54 + ((i * 29) % 72);
      const size = 4.5 + (i % 4) * 1.5;
      return {
        id: `${burstKey}-${i}`,
        style: {
          width: `${size}px`,
          height: `${size}px`,
          background: palette[i % palette.length],
          '--ps-dx': `${(Math.cos(angle) * dist).toFixed(1)}px`,
          '--ps-dy': `${(Math.sin(angle) * dist - 22).toFixed(1)}px`,
          '--ps-rot': `${(i * 53) % 360}deg`,
          animationDelay: `${((i % 5) * 0.018).toFixed(3)}s`,
        } as CSSProperties,
      };
    });
  }, [burstKey, boxTheme, perf.light, perf.reduced]);

  return (
    <div
      ref={stageRef}
      className="ps-box-stage"
      data-box-theme={boxTheme}
      onPointerEnter={() => {
        pointerRef.current.boxHover = true;
      }}
      onPointerLeave={() => {
        pointerRef.current.boxHover = false;
      }}
    >
      <div className="ps-box-halo" aria-hidden="true" />
      <div className="ps-box-shadow" aria-hidden="true" />
      <button type="button" className="ps-box-hit" aria-label={ariaLabel} onClick={triggerBurst}>
        <div className="ps-box-assembly">
          <div className="ps-box-base">
            <div className="ps-face ps-face--front">
              <span className="ps-ribbon-v" />
              <span className="ps-ribbon-h" />
              <span className="ps-sheen" />
              <span className="ps-medallion">
                <StarEmblemSvg />
              </span>
            </div>
            <div className="ps-face ps-face--back">
              <span className="ps-ribbon-v" />
              <span className="ps-ribbon-h" />
            </div>
            <div className="ps-face ps-face--left">
              <span className="ps-ribbon-v" />
              <span className="ps-ribbon-h" />
              <span className="ps-sheen" />
            </div>
            <div className="ps-face ps-face--right">
              <span className="ps-ribbon-v" />
              <span className="ps-ribbon-h" />
              <span className="ps-sheen" />
            </div>
            <div className="ps-face ps-face--top-inner" />
            <div className="ps-face ps-face--bottom" />
          </div>

          <div className="ps-box-lid">
            <div className="ps-lid-face ps-lid-face--front">
              <span className="ps-ribbon-v" />
              <span className="ps-sheen" />
            </div>
            <div className="ps-lid-face ps-lid-face--back">
              <span className="ps-ribbon-v" />
            </div>
            <div className="ps-lid-face ps-lid-face--left">
              <span className="ps-ribbon-v" />
              <span className="ps-sheen" />
            </div>
            <div className="ps-lid-face ps-lid-face--right">
              <span className="ps-ribbon-v" />
              <span className="ps-sheen" />
            </div>
            <div className="ps-lid-face ps-lid-face--top">
              <span className="ps-lid-rib-x" />
              <span className="ps-lid-rib-z" />
              <span className="ps-sheen" />
            </div>

            <div className="ps-bow" aria-hidden="true">
              <span className="ps-bow-tail ps-bow-tail--l" />
              <span className="ps-bow-tail ps-bow-tail--r" />
              <span className="ps-bow-loop ps-bow-loop--a" />
              <span className="ps-bow-loop ps-bow-loop--b" />
              <span className="ps-bow-loop ps-bow-loop--c" />
              <span className="ps-bow-loop ps-bow-loop--d" />
              <span className="ps-bow-knot" />
            </div>
          </div>
        </div>
      </button>

      {sparks.length > 0 && (
        <div className="ps-sparks" aria-hidden="true">
          {sparks.map((spark) => (
            <span key={spark.id} className="ps-spark" style={spark.style} />
          ))}
        </div>
      )}
    </div>
  );
});
