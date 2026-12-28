import { type CSSProperties, memo, useCallback, useMemo, useRef } from 'react';
import './gift-box-stage.css';

const PALETTES: Record<string, string[]> = {
  newyear: ['#fde047', '#fb7185', '#ffffff', '#38bdf8', '#f59e0b'],
  pink_y2k: ['#f472b6', '#fdf2f8', '#c084fc', '#fde047', '#ec4899'],
  noir_gold: ['#fef08a', '#f59e0b', '#ffffff', '#d97706', '#a8a29e'],
  cyber: ['#22d3ee', '#ec4899', '#a78bfa', '#34d399', '#ffffff'],
};

export const BoxStage3D = memo(function BoxStage3D({
  theme,
  open = false,
  burstKey = 0,
  onClick,
}: {
  theme: string;
  open?: boolean;
  burstKey?: number;
  onClick?: () => void;
}) {
  const cubeRef = useRef<HTMLDivElement | null>(null);

  const onMove = useCallback(
    (ev: React.PointerEvent<HTMLDivElement>) => {
      if (open || !cubeRef.current) return;
      const rect = ev.currentTarget.getBoundingClientRect();
      const nx = (ev.clientX - rect.left) / Math.max(1, rect.width) - 0.5;
      const ny = (ev.clientY - rect.top) / Math.max(1, rect.height) - 0.5;
      cubeRef.current.style.setProperty('--rx', `${(-14 - ny * 18).toFixed(1)}deg`);
      cubeRef.current.style.setProperty('--ry', `${(-22 + nx * 26).toFixed(1)}deg`);
    },
    [open],
  );

  const onLeave = useCallback(() => {
    if (!cubeRef.current) return;
    cubeRef.current.style.setProperty('--rx', '-14deg');
    cubeRef.current.style.setProperty('--ry', '-22deg');
  }, []);

  const sparks = useMemo(() => {
    if (burstKey <= 0) return [];
    const colors = PALETTES[theme] ?? PALETTES.newyear ?? ['#fde047'];
    return Array.from({ length: 28 }, (_, i) => {
      const angle = (Math.PI * 2 * i) / 28 + (i % 3) * 0.08;
      const dist = 65 + ((i * 37) % 95);
      return {
        id: `${burstKey}-${i}`,
        style: {
          background: colors[i % colors.length],
          '--dx': `${(Math.cos(angle) * dist).toFixed(1)}px`,
          '--dy': `${(Math.sin(angle) * dist - 34).toFixed(1)}px`,
          '--rot': `${(i * 47) % 360}deg`,
          animationDelay: `${((i % 7) * 0.02).toFixed(2)}s`,
        } as CSSProperties,
      };
    });
  }, [burstKey, theme]);

  return (
    <div
      className={open ? 'sgb-stage is-open' : 'sgb-stage'}
      data-theme={theme || 'newyear'}
      onPointerMove={onMove}
      onPointerLeave={onLeave}
    >
      <div className="sgb-stage__halo" aria-hidden="true" />
      <div className="sgb-beam" aria-hidden="true" />
      <div
        ref={cubeRef}
        className="sgb-cube"
        role={onClick ? 'button' : undefined}
        tabIndex={onClick ? 0 : undefined}
        onClick={onClick}
        onKeyDown={(e) => {
          if (onClick && (e.key === 'Enter' || e.key === ' ')) {
            e.preventDefault();
            onClick();
          }
        }}
      >
        <div className="sgb-box-lid">
          <div className="sgb-bow" />
        </div>
        <div className="sgb-box-base">
          <div className="sgb-emblem">★</div>
        </div>
      </div>
      {sparks.length > 0 && (
        <div className="sgb-sparks" aria-hidden="true">
          {sparks.map((s) => (
            <span key={s.id} className="sgb-spark" style={s.style} />
          ))}
        </div>
      )}
    </div>
  );
});
