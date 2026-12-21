import { isPageVisible, rpc, startVisibleRaf } from '../core';

function isProfiling(): boolean {
  return (
    typeof window !== 'undefined' &&
    new URLSearchParams(window.location.search).get('profile') === '1'
  );
}

function canSample(): boolean {
  return isPageVisible() && typeof document !== 'undefined' && document.hasFocus();
}

function detectWebgl(): { webglAvailable: boolean; renderer: string | null } {
  try {
    const canvas = document.createElement('canvas');
    const gl =
      (canvas.getContext('webgl2') as WebGLRenderingContext | null) ??
      (canvas.getContext('webgl') as WebGLRenderingContext | null);
    if (!gl) return { webglAvailable: false, renderer: null };
    const ext = gl.getExtension('WEBGL_debug_renderer_info');
    const renderer = ext ? String(gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) ?? '') : null;
    gl.getExtension('WEBGL_lose_context')?.loseContext();
    return { webglAvailable: true, renderer: renderer || null };
  } catch {
    return { webglAvailable: false, renderer: null };
  }
}

function sampleMedianFrameMs(durationMs: number, signal: { cancelled: boolean }): Promise<number> {
  return new Promise((resolve) => {
    const deltas: number[] = [];
    let start = 0;
    let last = 0;
    let finished = false;
    let stop = () => {};

    const done = () => {
      if (finished) return;
      finished = true;
      stop();
      if (deltas.length === 0) {
        resolve(0);
        return;
      }
      deltas.sort((a, b) => a - b);
      resolve(deltas[Math.floor(deltas.length / 2)] ?? 0);
    };

    const timer = window.setTimeout(done, durationMs + 500);
    stop = startVisibleRaf(
      (now) => {
        if (signal.cancelled) {
          window.clearTimeout(timer);
          done();
          return;
        }
        if (start === 0) {
          start = now;
          last = now;
          return;
        }
        const delta = now - last;
        last = now;
        if (delta > 0 && delta < 1000) deltas.push(delta);
        if (now - start >= durationMs) {
          window.clearTimeout(timer);
          done();
        }
      },
      {
        onHide: () => {
          window.clearTimeout(timer);
          done();
        },
      },
    );
  });
}

function sleep(ms: number, signal: { cancelled: boolean }): Promise<boolean> {
  return new Promise((resolve) => {
    const id = window.setTimeout(() => resolve(!signal.cancelled), ms);
    if (signal.cancelled) {
      window.clearTimeout(id);
      resolve(false);
    }
  });
}

export function startPerfProbe(): () => void {
  const signal = { cancelled: false };
  if (isProfiling()) return () => {};

  void (async () => {
    const plan = await rpc('settings.desktop_perf_probe_plan').catch(() => null);
    if (signal.cancelled || !plan || plan.kind !== 'sample') return;
    if (!(await sleep(plan.delay_ms, signal))) return;
    if (!canSample()) return;

    const { webglAvailable, renderer } = detectWebgl();
    const medianFrameMs = await sampleMedianFrameMs(plan.duration_ms, signal);
    if (signal.cancelled) return;

    const first = await rpc('settings.desktop_report_perf_probe', {
      webgl_available: webglAvailable,
      renderer,
      median_frame_ms: medianFrameMs,
      resample_frame_ms: null,
      focused_visible: canSample(),
    }).catch(() => null);

    if (signal.cancelled || !first || typeof first !== 'object' || !('resample' in first)) {
      return;
    }

    if (!(await sleep(first.resample.delay_ms, signal))) return;
    if (!canSample()) return;

    const resampleFrameMs = await sampleMedianFrameMs(first.resample.duration_ms, signal);
    if (signal.cancelled) return;

    await rpc('settings.desktop_report_perf_probe', {
      webgl_available: webglAvailable,
      renderer,
      median_frame_ms: medianFrameMs,
      resample_frame_ms: resampleFrameMs,
      focused_visible: canSample(),
    }).catch(() => {});
  })();

  return () => {
    signal.cancelled = true;
  };
}
