import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { usePageVisible } from '../../core';
import type { BackdropLuminance, BackdropTone } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useReducedMotion } from '../../ui';
import { BlurImage } from '../media/BlurImage';
import { grainDataUrl } from './grain';
import { fitCanvas, type MotionTarget, paintStill, runMotion } from './motion';
import { scrimAlpha, useSchemeTokens } from './scrim';

const CANVAS_SCALE = 0.5;
const FADE_MS = 500;
const FALLBACK_LIGHT: BackdropLuminance = { mean: 0.5, low: 0, high: 1 };

export interface StageProps {
  src: string;
  placeholder?: string;
  light?: BackdropLuminance;
  motion: BackdropTone | null;
  motionFps?: number;
  held?: boolean;
  onFail?: () => void;
}

const Scrim = memo(function Scrim({ light }: { light: BackdropLuminance }) {
  const tokens = useSchemeTokens();
  const alpha = useMemo(() => scrimAlpha(light, tokens), [light, tokens]);
  const top = Math.min(0.96, alpha + 0.1);
  return (
    <>
      <div
        className="ch-bg-stage__scrim"
        style={{
          background: `linear-gradient(180deg, rgb(var(--paper) / ${top}) 0%, rgb(var(--paper) / ${alpha}) 34%, rgb(var(--paper) / ${alpha}) 100%)`,
        }}
      />
      <div className="ch-bg-stage__tint" />
    </>
  );
});

const MotionCanvas = memo(function MotionCanvas({
  image,
  tone,
  motionFps,
  held,
}: {
  image: HTMLImageElement;
  tone: BackdropTone;
  motionFps: number;
  held: boolean;
}) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const reduced = useReducedMotion();
  const pageVisible = usePageVisible();
  const animated = motionFps > 0 && !reduced;
  const [onScreen, setOnScreen] = useState(true);

  useEffect(() => {
    const node = canvasRef.current;
    if (!node || !animated) return;
    const observer = new IntersectionObserver(([entry]) => {
      if (entry) setOnScreen(entry.isIntersecting);
    });
    observer.observe(node);
    return () => observer.disconnect();
  }, [animated]);

  const mode = !animated ? 'still' : !pageVisible || held || !onScreen ? 'paused' : 'live';

  useEffect(() => {
    const node = canvasRef.current;
    if (!node || mode === 'paused') return;
    const target: MotionTarget = {
      canvas: node,
      image,
      tone,
      scale: CANVAS_SCALE,
    };
    fitCanvas(target);
    if (mode === 'still') paintStill(target);
    const observer = new ResizeObserver(() => {
      if (fitCanvas(target) && mode === 'still') paintStill(target);
    });
    observer.observe(node);
    const stop = mode === 'live' ? runMotion(target, motionFps) : undefined;
    if (mode === 'live') image.style.willChange = 'transform';
    return () => {
      observer.disconnect();
      stop?.();
      image.style.willChange = '';
    };
  }, [image, tone, mode, motionFps]);

  return <canvas ref={canvasRef} className="ch-bg-stage__canvas" />;
});

export const BackdropStage = memo(function BackdropStage({
  src,
  placeholder,
  light = FALLBACK_LIGHT,
  motion,
  motionFps = 30,
  held = false,
  onFail,
}: StageProps) {
  const [image, setImage] = useState<HTMLImageElement | null>(null);
  const [readySrc, setReadySrc] = useState<string | null>(null);
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  const ready = readySrc === src && brokenSrc !== src;
  const grainUrl = useMemo(() => (motion && ready ? grainDataUrl() : null), [motion, ready]);

  const onImgRef = useCallback(
    (el: HTMLImageElement | null) => {
      setImage(el);
      if (el?.complete && el.naturalWidth > 0) setReadySrc(src);
    },
    [src],
  );

  return (
    <ProfileScope id="chat-backdrop-stage">
      <div aria-hidden="true" className="ch-bg-stage">
        {placeholder && <BlurImage src={placeholder} covered={ready} holdMs={FADE_MS} />}
        {brokenSrc !== src && (
          <img
            ref={onImgRef}
            src={src}
            alt=""
            decoding="async"
            draggable={false}
            onLoad={() => setReadySrc(src)}
            onError={() => {
              setBrokenSrc(src);
              onFail?.();
            }}
            className={ready ? 'ch-bg-stage__img is-ready' : 'ch-bg-stage__img'}
            style={{ transform: motion ? 'scale(1.07)' : undefined }}
          />
        )}
        {motion && ready && image && (
          <MotionCanvas image={image} tone={motion} motionFps={motionFps} held={held} />
        )}
        {grainUrl && (
          <div
            className="ch-bg-stage__grain"
            data-tone={motion}
            style={{ backgroundImage: `url(${grainUrl})` }}
            aria-hidden="true"
          />
        )}
        <Scrim light={light} />
      </div>
    </ProfileScope>
  );
});
