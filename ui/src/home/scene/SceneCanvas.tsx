import { memo, useEffect, useRef } from 'react';
import type { DeckSceneMotion } from '../../core/gen/rpc';
import {
  type AmbientMatter,
  createAmbientMatter,
  type SceneColors,
  stillReaction,
} from './ambientMatter';
import { type SceneClock, type ScrollPauseHandle, startSceneLoop } from './sceneLoop';

export const SceneCanvas = memo(function SceneCanvas({
  colors,
  motion,
  running,
  scrollPause,
}: {
  colors: SceneColors;
  motion: DeckSceneMotion;
  running: boolean;
  scrollPause: ScrollPauseHandle;
}) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const rendererRef = useRef<AmbientMatter | null>(null);
  const clockRef = useRef<SceneClock>({ phase: 0 });
  const colorsRef = useRef(colors);
  colorsRef.current = colors;
  const motionRef = useRef(motion);
  motionRef.current = motion;

  useEffect(() => {
    const canvas = canvasRef.current;
    const field = canvas?.parentElement;
    if (!canvas || !field) return;

    const redraw = () => rendererRef.current?.draw(clockRef.current.phase, stillReaction, 0);
    const resize = (width: number, height: number) => {
      if (!width || !height) return;
      const scale = Math.min(1, motionRef.current.long_side / Math.max(width, height));
      canvas.width = Math.max(1, Math.round(width * scale));
      canvas.height = Math.max(1, Math.round(height * scale));
      redraw();
    };
    const create = () => {
      rendererRef.current = createAmbientMatter(canvas, motionRef.current);
      rendererRef.current?.setColors(colorsRef.current);
      resize(field.clientWidth, field.clientHeight);
    };
    const lose = (event: Event) => {
      event.preventDefault();
      rendererRef.current = null;
    };

    create();
    const observer = new ResizeObserver(([entry]) => {
      if (entry) resize(entry.contentRect.width, entry.contentRect.height);
    });
    observer.observe(field);
    canvas.addEventListener('webglcontextlost', lose);
    canvas.addEventListener('webglcontextrestored', create);

    return () => {
      observer.disconnect();
      canvas.removeEventListener('webglcontextlost', lose);
      canvas.removeEventListener('webglcontextrestored', create);
      rendererRef.current?.destroy();
      rendererRef.current = null;
    };
  }, []);

  useEffect(() => {
    rendererRef.current?.setMotion(motion);
    rendererRef.current?.setColors(colors);
    // While the loop is running the next frame picks up the new colors. Drawing
    // an extra still frame here makes the wave visibly dim/black for one frame
    // on track changes.
    if (!running) rendererRef.current?.draw(clockRef.current.phase, stillReaction, 0);
  }, [colors, motion, running]);

  useEffect(() => {
    if (!running) return;
    return startSceneLoop(
      () => rendererRef.current,
      clockRef.current,
      () => motionRef.current,
      scrollPause,
    );
  }, [running, scrollPause]);

  return (
    <canvas
      ref={canvasRef}
      className="deck-scene__canvas"
      width={motion.long_side}
      height={Math.round((motion.long_side * 333) / 420)}
    />
  );
});
