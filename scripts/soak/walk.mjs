import { sleep } from './cdp.mjs';

const ROUTES = [
  { path: '/home', scroll: true, play: true },
  { path: '/discover', scroll: true, tabs: '[data-ui="discover-stations"] [data-ui="tab"]' },
  { path: '/moments', scroll: true },
  { path: '/recap', scroll: true },
  { path: '/search', scroll: true, searchQuery: 'Night', tabs: '[data-ui="search-tabs"] [data-ui="tab"]' },
  { path: '/library', scroll: true },
  { path: '/library/likes', scroll: true },
  { path: '/library/history', scroll: true },
  { path: '/library/playlists', scroll: true },
  { path: '/library/following', scroll: true },
  { path: '/library/superlikes', scroll: true },
  { path: '/library/stats', scroll: true },
  { path: '/library/dislikes', scroll: true },
  { path: '/playlist/soundcloud%3Aplaylists%3A501', scroll: true, play: true },
  { path: '/album/alb-1', scroll: true },
  { path: '/track/soundcloud%3Atracks%3A101', scroll: true, trackPage: true },
  { path: '/artist/11', scroll: true, tabs: '[role="tab"]' },
  { path: '/user/soundcloud%3Ausers%3A7', scroll: true },
  { path: '/user/soundcloud%3Ausers%3A11', scroll: true },
  { path: '/offline', scroll: true },
  { path: '/offline/likes', scroll: true },
  { path: '/offline/playlists', scroll: true },
  { path: '/offline/cached', scroll: true },
  { path: '/offline/local', scroll: true },
  { path: '/star', scroll: true },
  { path: '/chats', scroll: true },
];

async function navigateUi(cdp, targetPath) {
  await cdp.evalJs(`(() => {
    const target = ${JSON.stringify(targetPath)};
    const anchors = Array.from(document.querySelectorAll('a[href]'));
    const match = anchors.find((a) => {
      try {
        const u = new URL(a.href, window.location.origin);
        return u.pathname === target;
      } catch {
        return false;
      }
    });
    if (match) {
      match.click();
      return true;
    }
    const nextIdx = ((window.history.state && typeof window.history.state.__scdIdx === 'number')
      ? window.history.state.__scdIdx
      : 0) + 1;
    window.history.pushState({ __scdIdx: nextIdx }, '', target + window.location.search);
    window.dispatchEvent(new PopStateEvent('popstate', { state: { __scdIdx: nextIdx } }));
    return false;
  })()`);
}

async function scrollContainerToEndAndBack(cdp, selector, signal) {
  const maxSteps = 22;
  const info = await cdp.evalJs(`(() => {
    const el = document.querySelector(${JSON.stringify(selector)});
    if (!el) return null;
    return { scrollHeight: el.scrollHeight, clientHeight: el.clientHeight };
  })()`);
  if (!info || info.scrollHeight <= info.clientHeight + 20) return;

  const span = info.scrollHeight - info.clientHeight;
  const step = Math.max(400, Math.ceil(span / maxSteps));
  let pos = 0;

  for (let i = 0; i < maxSteps && !signal.stopped; i++) {
    pos = Math.min(pos + step, span);
    const curSpan = await cdp.evalJs(`(() => {
      const el = document.querySelector(${JSON.stringify(selector)});
      if (!el) return 0;
      el.scrollTop = ${pos};
      return Math.max(0, el.scrollHeight - el.clientHeight);
    })()`);
    await sleep(65);
    if (pos >= curSpan) break;
  }

  const endSpan = await cdp.evalJs(`(() => {
    const el = document.querySelector(${JSON.stringify(selector)});
    if (!el) return 0;
    el.scrollTop = el.scrollHeight;
    return Math.max(0, el.scrollHeight - el.clientHeight);
  })()`);
  await sleep(90);

  pos = endSpan;
  const backStep = Math.max(500, Math.ceil(Math.max(1, endSpan) / 14));
  for (let i = 0; i < 16 && pos > 0 && !signal.stopped; i++) {
    pos = Math.max(0, pos - backStep);
    await cdp.evalJs(`(() => {
      const el = document.querySelector(${JSON.stringify(selector)});
      if (el) el.scrollTop = ${pos};
    })()`);
    await sleep(55);
  }
}

async function clickSelector(cdp, selector) {
  return cdp.evalJs(`(() => {
    const el = document.querySelector(${JSON.stringify(selector)});
    if (!el || el.disabled) return false;
    el.click();
    return true;
  })()`);
}

async function clickTabs(cdp, selector, signal) {
  const count = await cdp.evalJs(
    `document.querySelectorAll(${JSON.stringify(selector)}).length`,
    false,
  );
  const limit = Math.min(Number(count) || 0, 6);
  for (let i = 0; i < limit && !signal.stopped; i++) {
    await cdp.evalJs(`(() => {
      const list = document.querySelectorAll(${JSON.stringify(selector)});
      const el = list[${i}];
      if (el && !el.disabled) el.click();
    })()`);
    await sleep(180);
  }
}

async function typeSearch(cdp, query) {
  await cdp.evalJs(`(() => {
    const input = document.querySelector('[data-ui="search"] input, input[type="search"]');
    if (!input) return false;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')?.set;
    if (setter) setter.call(input, ${JSON.stringify(query)});
    else input.value = ${JSON.stringify(query)};
    input.dispatchEvent(new Event('input', { bubbles: true }));
    return true;
  })()`);
}

async function exercisePlayerAndDrawers(cdp, signal) {
  if (signal.stopped) return;
  await navigateUi(cdp, '/library');
  await sleep(300);

  if (await clickSelector(cdp, '[data-ui="player-queue"]')) {
    await sleep(320);
    await scrollContainerToEndAndBack(cdp, '[data-ui="queue"] [data-scroll-root]', signal);
    await clickSelector(cdp, '[data-ui="player-queue"]');
    await sleep(180);
  }

  if (!signal.stopped && (await clickSelector(cdp, '[data-ui="player-lyrics"]'))) {
    await sleep(450);
    await scrollContainerToEndAndBack(cdp, '[data-ui="lyrics-panel"] [data-scroll-root], [data-ui="lyrics-panel"]', signal);
    await clickSelector(cdp, '[data-ui="player-lyrics"]');
    await sleep(200);
  }

  if (!signal.stopped && (await clickSelector(cdp, '[data-ui="player-sound"]'))) {
    await sleep(260);
    await clickSelector(cdp, '[data-ui="player-sound"]');
    await sleep(160);
  }

  if (!signal.stopped) {
    await cdp.evalJs(`(() => {
      const transport = document.querySelector('[data-ui="player-transport"]');
      if (!transport) return;
      const btns = Array.from(transport.querySelectorAll('button'));
      if (btns[3]) btns[3].click();
    })()`);
    await sleep(350);
    await clickSelector(cdp, '[data-ui="play-button"]');
    await sleep(200);
    await clickSelector(cdp, '[data-ui="play-button"]');
    await sleep(200);
  }
}

async function walkSettings(cdp, signal) {
  if (signal.stopped) return;
  await navigateUi(cdp, '/settings');
  await sleep(320);
  const navCount = Number(
    await cdp.evalJs(`document.querySelectorAll('[data-ui="settings-nav-item"]').length`, false),
  );
  for (let i = 0; i < navCount && !signal.stopped; i++) {
    await cdp.evalJs(`(() => {
      const items = document.querySelectorAll('[data-ui="settings-nav-item"]');
      if (items[${i}]) items[${i}].click();
    })()`);
    await sleep(220);
    await scrollContainerToEndAndBack(cdp, '[data-ui="main"]', signal);

    const tabCount = Number(
      await cdp.evalJs(`document.querySelectorAll('[data-ui="settings-tab"]').length`, false),
    );
    for (let t = 0; t < tabCount && !signal.stopped; t++) {
      await cdp.evalJs(`(() => {
        const tabs = document.querySelectorAll('[data-ui="settings-tab"]');
        if (tabs[${t}]) tabs[${t}].click();
      })()`);
      await sleep(200);
      await scrollContainerToEndAndBack(cdp, '[data-ui="main"]', signal);
    }
  }
}

async function walkBackHistory(cdp, steps, signal) {
  for (let i = 0; i < steps && !signal.stopped; i++) {
    const clicked = await clickSelector(cdp, '[data-ui="titlebar-navigation"] button:first-child');
    if (!clicked) break;
    await sleep(260);
  }
}

export async function waitForAppReady(cdp, timeoutMs = 30000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const ready = await cdp
      .evalJs(`Boolean(document.querySelector('[data-ui="main"]'))`, false, 5000)
      .catch(() => false);
    if (ready) return;
    await sleep(250);
  }
  throw new Error('App UI did not mount [data-ui="main"] within timeout');
}

async function yieldToSampler(gate, signal) {
  if (signal.stopped || !gate) return;
  await gate.waitClear();
}

export async function runWalkCycle(cdp, signal, stats, gate) {
  for (const step of ROUTES) {
    if (signal.stopped) return;
    await yieldToSampler(gate, signal);
    await navigateUi(cdp, step.path);
    await sleep(320);
    if (step.searchQuery && !signal.stopped) {
      await yieldToSampler(gate, signal);
      await typeSearch(cdp, step.searchQuery);
      await sleep(320);
    }
    if (step.tabs && !signal.stopped) {
      await yieldToSampler(gate, signal);
      await clickTabs(cdp, step.tabs, signal);
    }
    if (step.scroll && !signal.stopped) {
      await yieldToSampler(gate, signal);
      await scrollContainerToEndAndBack(cdp, '[data-ui="main"]', signal);
    }
    if (step.play && !signal.stopped) {
      await yieldToSampler(gate, signal);
      await clickSelector(cdp, '[data-ui="main"] [data-ui="play-button"]');
      await sleep(220);
    }
    stats.routesVisited.add(step.path);
  }

  await yieldToSampler(gate, signal);
  await exercisePlayerAndDrawers(cdp, signal);
  await yieldToSampler(gate, signal);
  await walkSettings(cdp, signal);
  stats.routesVisited.add('/settings');
  await yieldToSampler(gate, signal);
  await walkBackHistory(cdp, 4, signal);
  stats.cycles += 1;
}
