// biome-ignore-all lint/correctness/useHookAtTopLevel: tests invoke the gesture hook with a minimal React hook runtime
import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { createUiVite } from './harness.mjs';

const VIRTUALS = {
  'moments-gesture-react': '\0virtual:moments-gesture-react',
  'moment-wave-react': '\0virtual:moment-wave-react',
  'moment-wave-core': '\0virtual:moment-wave-core',
  'moment-wave-ui': '\0virtual:moment-wave-ui',
  'moment-wave-clock': '\0virtual:moment-wave-clock',
};

function gestureVitePlugin() {
  return {
    name: 'virtual-moments-gestures',
    enforce: 'pre',
    transform(code, id) {
      if (id.endsWith('/src/moments/useMomentsGestures.ts')) {
        return code.replace("from 'react'", "from 'virtual:moments-gesture-react'");
      }
      if (id.endsWith('/src/moments/MomentWave.tsx')) {
        return code
          .replace("from 'react'", "from 'virtual:moment-wave-react'")
          .replace("from '../core'", "from 'virtual:moment-wave-core'")
          .replace("from '../ui'", "from 'virtual:moment-wave-ui'")
          .replace("from './momentClock'", "from 'virtual:moment-wave-clock'");
      }
      return null;
    },
    resolveId(source) {
      if (source.startsWith('virtual:')) {
        const key = source.slice('virtual:'.length);
        return key in VIRTUALS ? VIRTUALS[key] : null;
      }
      return null;
    },
    load(id) {
      if (id === VIRTUALS['moments-gesture-react']) {
        return `function rt() { return globalThis.__momentsGestureRuntime; }
          export function useRef(initial) {
            const runtime = rt();
            const at = runtime.index++;
            if (runtime.refs.length <= at) runtime.refs[at] = { current: initial };
            return runtime.refs[at];
          }
          export function useEffect(effect) {
            rt().effects.push(effect);
          }`;
      }
      if (id === VIRTUALS['moment-wave-react']) {
        return `function rt() { return globalThis.__momentWaveRuntime; }
          export function memo(fn) { return fn; }
          export function useRef(initial) {
            const runtime = rt();
            const at = runtime.index++;
            if (runtime.refs.length <= at) runtime.refs[at] = { current: initial };
            return runtime.refs[at];
          }
          export function useEffect(effect) {
            rt().effects.push(effect);
          }`;
      }
      if (id === VIRTUALS['moment-wave-core']) {
        return `export function rpc(method, args) {
          globalThis.__momentWaveRpc.push({ method, args });
          return Promise.resolve(null);
        }`;
      }
      if (id === VIRTUALS['moment-wave-ui']) {
        return `export function formatTime(seconds) {
          const total = Math.max(0, Math.floor(seconds));
          return Math.floor(total / 60) + ':' + String(total % 60).padStart(2, '0');
        }`;
      }
      if (id === VIRTUALS['moment-wave-clock']) {
        return `export function driveMomentProgress(urn, startMs, lengthMs, onShare) {
          globalThis.__momentWaveDrive = { urn, startMs, lengthMs, onShare };
          return () => { globalThis.__momentWaveDriveStopped = true; };
        }`;
      }
      return null;
    },
  };
}

let vite;
const previousElement = globalThis.Element;

before(async () => {
  globalThis.Element = class Element {};
  vite = await createUiVite([gestureVitePlugin()]);
});

after(async () => {
  await vite.close();
  if (previousElement === undefined) delete globalThis.Element;
  else globalThis.Element = previousElement;
});

function flushEffects(runtime) {
  const cleanups = [];
  for (const effect of runtime.effects) {
    const cleanup = effect();
    if (typeof cleanup === 'function') cleanups.push(cleanup);
  }
  runtime.effects = [];
  return () => {
    for (const cleanup of cleanups.splice(0)) cleanup();
  };
}

function createStage() {
  const listeners = new Map();
  const captured = new Set();
  return {
    clientHeight: 800,
    captured,
    addEventListener(type, fn) {
      const list = listeners.get(type) ?? [];
      list.push(fn);
      listeners.set(type, list);
    },
    removeEventListener(type, fn) {
      const list = listeners.get(type) ?? [];
      listeners.set(
        type,
        list.filter((item) => item !== fn),
      );
    },
    dispatch(type, event) {
      for (const fn of listeners.get(type) ?? []) fn(event);
    },
    listenerCount() {
      let total = 0;
      for (const list of listeners.values()) total += list.length;
      return total;
    },
    setPointerCapture(id) {
      captured.add(id);
    },
    hasPointerCapture(id) {
      return captured.has(id);
    },
    releasePointerCapture(id) {
      captured.delete(id);
    },
  };
}

function pointerEvent(extra = {}) {
  return {
    pointerId: 1,
    pointerType: 'touch',
    button: 0,
    clientX: 100,
    clientY: 500,
    target: null,
    preventDefault() {},
    ...extra,
  };
}

function setupMomentsGestures(canPrev = true, canNext = true) {
  const runtime = {
    index: 0,
    refs: [],
    effects: [],
  };
  globalThis.__momentsGestureRuntime = runtime;
  const calls = { steps: [], toggles: 0 };
  const { useMomentsGestures } = useMomentsGesturesModule;
  const { stageRef, cardRef } = useMomentsGestures({
    onStep: (delta) => calls.steps.push(delta),
    onToggle: () => {
      calls.toggles += 1;
    },
    canPrev,
    canNext,
  });
  const stage = createStage();
  const card = { style: {} };
  stageRef.current = stage;
  cardRef.current = card;
  const cleanup = flushEffects(runtime);
  return { runtime, calls, stage, card, cleanup };
}

let useMomentsGesturesModule;

test('Moments pointercancel under the threshold snaps the card back without stepping', async () => {
  useMomentsGesturesModule = await vite.ssrLoadModule('/src/moments/useMomentsGestures.ts');
  const previousInnerHeight = globalThis.window.innerHeight;
  globalThis.window.innerHeight = 900;
  const { calls, stage, card, cleanup } = setupMomentsGestures();
  try {
    stage.dispatch('pointerdown', pointerEvent());
    stage.dispatch('pointermove', pointerEvent({ clientY: 510, preventDefault() {} }));
    assert.equal(stage.captured.has(1), true);
    assert.match(card.style.transform, /translate3d\(0, 8\.2px, 0\)/);
    assert.equal(card.style.transition, 'none');

    let clickStopped = false;
    stage.dispatch('pointercancel', pointerEvent({ clientY: 510 }));
    stage.dispatch('click', {
      stopPropagation() {
        clickStopped = true;
      },
      preventDefault() {},
    });

    assert.deepEqual(calls.steps, []);
    assert.equal(stage.captured.has(1), false);
    assert.equal(card.style.transform, '');
    assert.equal(card.style.opacity, '');
    assert.equal(card.style.transition, 'transform 260ms var(--ease-apple), opacity 260ms ease');
    assert.equal(clickStopped, false);

    stage.dispatch('pointerup', pointerEvent({ clientY: 510 }));
    assert.deepEqual(calls.steps, []);
  } finally {
    cleanup();
    globalThis.window.innerHeight = previousInnerHeight;
    delete globalThis.__momentsGestureRuntime;
  }
  assert.equal(stage.listenerCount(), 0);
});

test('Moments pointercancel after a long drag always snaps back without stepping or swallowing click', async () => {
  useMomentsGesturesModule = await vite.ssrLoadModule('/src/moments/useMomentsGestures.ts');
  const previousInnerHeight = globalThis.window.innerHeight;
  globalThis.window.innerHeight = 900;
  const { calls, stage, card, cleanup } = setupMomentsGestures(true, true);
  try {
    stage.dispatch('pointerdown', pointerEvent());
    stage.dispatch('pointermove', pointerEvent({ clientY: 360, preventDefault() {} }));
    assert.equal(stage.captured.has(1), true);
    assert.match(card.style.transform, /translate3d\(0, -114\.8px, 0\)/);

    stage.dispatch('pointercancel', pointerEvent({ clientY: 360 }));
    assert.deepEqual(calls.steps, []);
    assert.equal(stage.captured.has(1), false);
    assert.equal(card.style.transform, '');
    assert.equal(card.style.opacity, '');
    assert.equal(card.style.transition, 'transform 260ms var(--ease-apple), opacity 260ms ease');

    let clickStopped = false;
    stage.dispatch('click', {
      stopPropagation() {
        clickStopped = true;
      },
      preventDefault() {},
    });
    assert.equal(clickStopped, false);
  } finally {
    cleanup();
    globalThis.window.innerHeight = previousInnerHeight;
    delete globalThis.__momentsGestureRuntime;
  }
});

test('Moments pointercancel without a target does not advance the stage', async () => {
  useMomentsGesturesModule = await vite.ssrLoadModule('/src/moments/useMomentsGestures.ts');
  const previousInnerHeight = globalThis.window.innerHeight;
  globalThis.window.innerHeight = 900;
  const { calls, stage, card, cleanup } = setupMomentsGestures(true, false);
  try {
    stage.dispatch('pointerdown', pointerEvent());
    stage.dispatch('pointermove', pointerEvent({ clientY: 360, preventDefault() {} }));
    stage.dispatch('pointercancel', pointerEvent({ clientY: 360 }));
    assert.deepEqual(calls.steps, []);
    assert.equal(card.style.transform, '');
  } finally {
    cleanup();
    globalThis.window.innerHeight = previousInnerHeight;
    delete globalThis.__momentsGestureRuntime;
  }
});

test('MomentWave pointercancel clears the gesture without seeking and a later tap still seeks', async () => {
  const runtime = { index: 0, refs: [], effects: [] };
  globalThis.__momentWaveRuntime = runtime;
  globalThis.__momentWaveRpc = [];
  globalThis.__momentWaveDrive = null;
  globalThis.__momentWaveDriveStopped = false;
  const { MomentWave } = await vite.ssrLoadModule('/src/moments/MomentWave.tsx');

  const out = MomentWave({
    urn: 'soundcloud:tracks:1',
    startMs: 1000,
    lengthMs: 10000,
    bars: [0.4, 0.8],
  });
  const root = {
    style: {
      values: {},
      setProperty(name, value) {
        this.values[name] = value;
      },
    },
  };
  const clock = { textContent: '' };
  runtime.refs[0].current = root;
  runtime.refs[1].current = clock;
  const cleanup = flushEffects(runtime);
  try {
    assert.equal(globalThis.__momentWaveDrive.urn, 'soundcloud:tracks:1');
    const wave = out.props.children[0];
    const box = { left: 0, width: 200 };
    const captured = new Set();
    const target = {
      getBoundingClientRect: () => box,
      setPointerCapture(id) {
        captured.add(id);
      },
      hasPointerCapture: (id) => captured.has(id),
      releasePointerCapture(id) {
        captured.delete(id);
      },
    };
    const event = (overrides = {}) => ({
      pointerId: 7,
      pointerType: 'touch',
      button: 0,
      clientX: 100,
      clientY: 100,
      currentTarget: target,
      preventDefault() {},
      stopPropagation() {},
      ...overrides,
    });

    wave.props.onPointerDown(event());
    wave.props.onPointerMove(event({ clientX: 190 }));
    assert.equal(root.style.values['--sw-progress'], '95%');
    assert.equal(clock.textContent, '0:09');
    assert.equal(globalThis.__momentWaveRpc.length, 0);
    assert.equal(runtime.refs[2].current, true, 'drag holds progress updates');
    assert.equal(captured.has(7), true);

    globalThis.__momentWaveDrive.onShare(0.25);
    assert.equal(root.style.values['--sw-progress'], '95%');

    wave.props.onPointerCancel(event({ clientX: 190 }));
    assert.equal(globalThis.__momentWaveRpc.length, 0);
    assert.equal(runtime.refs[2].current, false, 'cancel releases the scrub hold');
    assert.equal(captured.has(7), false, 'cancel releases pointer capture');

    wave.props.onPointerMove(event({ clientX: 40 }));
    assert.equal(root.style.values['--sw-progress'], '95%');
    wave.props.onPointerUp(event({ clientX: 40 }));
    assert.equal(globalThis.__momentWaveRpc.length, 0);

    wave.props.onPointerDown(event({ clientX: 100, clientY: 100 }));
    wave.props.onPointerUp(event({ clientX: 100, clientY: 100 }));
    assert.deepEqual(globalThis.__momentWaveRpc, [
      { method: 'ui.moments_seek', args: { share: 0.5 } },
    ]);
    assert.equal(root.style.values['--sw-progress'], '50%');
    assert.equal(runtime.refs[2].current, false);

    globalThis.__momentWaveDrive.onShare(0.25);
    assert.equal(root.style.values['--sw-progress'], '25%');
    assert.equal(clock.textContent, '0:02');
  } finally {
    cleanup();
    assert.equal(globalThis.__momentWaveDriveStopped, true);
    delete globalThis.__momentWaveRuntime;
    delete globalThis.__momentWaveRpc;
    delete globalThis.__momentWaveDrive;
    delete globalThis.__momentWaveDriveStopped;
  }
});

test('MomentWave unmount clears the scrub hold and releases pointer capture', async () => {
  const runtime = { index: 0, refs: [], effects: [] };
  globalThis.__momentWaveRuntime = runtime;
  globalThis.__momentWaveRpc = [];
  globalThis.__momentWaveDrive = null;
  globalThis.__momentWaveDriveStopped = false;
  const { MomentWave } = await vite.ssrLoadModule('/src/moments/MomentWave.tsx');

  const out = MomentWave({
    urn: 'soundcloud:tracks:2',
    startMs: 0,
    lengthMs: 10000,
    bars: [0.5],
  });
  const captured = new Set();
  const root = {
    style: {
      values: {},
      setProperty(name, value) {
        this.values[name] = value;
      },
    },
    getBoundingClientRect: () => ({ left: 0, width: 100 }),
    setPointerCapture(id) {
      captured.add(id);
    },
    hasPointerCapture: (id) => captured.has(id),
    releasePointerCapture(id) {
      captured.delete(id);
    },
  };
  const clock = { textContent: '' };
  runtime.refs[0].current = root;
  runtime.refs[1].current = clock;
  const cleanup = flushEffects(runtime);
  const target = root;
  const event = (overrides = {}) => ({
    pointerId: 9,
    pointerType: 'touch',
    button: 0,
    clientX: 10,
    clientY: 10,
    currentTarget: target,
    preventDefault() {},
    stopPropagation() {},
    ...overrides,
  });
  try {
    const wave = out.props.children[0];
    wave.props.onPointerDown(event());
    wave.props.onPointerMove(event({ clientX: 80 }));
    assert.equal(runtime.refs[2].current, true);
    assert.equal(captured.has(9), true);

    cleanup();
    assert.equal(runtime.refs[2].current, false);
    assert.equal(captured.has(9), false);
    assert.equal(globalThis.__momentWaveDriveStopped, true);
  } finally {
    cleanup();
    delete globalThis.__momentWaveRuntime;
    delete globalThis.__momentWaveRpc;
    delete globalThis.__momentWaveDrive;
    delete globalThis.__momentWaveDriveStopped;
  }
});
