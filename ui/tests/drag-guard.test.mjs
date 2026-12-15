import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite } from './harness.mjs';

let vite;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

class FakeElement {
  constructor(tag, attrs = {}, parent = null) {
    this.tagName = tag.toUpperCase();
    this.attrs = new Map(Object.entries(attrs).map(([k, v]) => [k.toLowerCase(), String(v)]));
    this.parentElement = parent;
    this.children = [];
    this.isConnected = true;
    if (parent) parent.children.push(this);
  }

  getAttribute(name) {
    const val = this.attrs.get(name.toLowerCase());
    return val === undefined ? null : val;
  }

  setAttribute(name, value) {
    this.attrs.set(name.toLowerCase(), String(value));
  }

  hasAttribute(name) {
    return this.attrs.has(name.toLowerCase());
  }

  contains(node) {
    let cur = node;
    while (cur) {
      if (cur === this) return true;
      cur = cur.parentElement ?? null;
    }
    return false;
  }

  matchesOne(raw) {
    const sel = raw.trim();
    if (!sel) return false;
    if (sel === '[draggable="true"]') return this.getAttribute('draggable') === 'true';
    const attrEq = sel.match(/^\[([^=\]]+)="([^"]*)"\]$/);
    if (attrEq) return this.getAttribute(attrEq[1]) === attrEq[2];
    const attrHas = sel.match(/^\[([^\]]+)\]$/);
    if (attrHas) return this.hasAttribute(attrHas[1]);
    return this.tagName.toLowerCase() === sel.toLowerCase();
  }

  matches(selector) {
    return selector.split(',').some((part) => this.matchesOne(part));
  }

  closest(selector) {
    let cur = this;
    while (cur) {
      if (cur.matches(selector)) return cur;
      cur = cur.parentElement;
    }
    return null;
  }
}

function createFakeBus() {
  const listeners = new Map();
  return {
    addEventListener(type, fn) {
      const list = listeners.get(type) ?? [];
      list.push(fn);
      listeners.set(type, list);
    },
    removeEventListener(type, fn) {
      const list = listeners.get(type);
      if (!list) return;
      const idx = list.indexOf(fn);
      if (idx >= 0) list.splice(idx, 1);
    },
    dispatch(type, target, extra = {}) {
      let defaultPrevented = false;
      let stopped = false;
      const event = {
        type,
        target,
        button: 0,
        ...extra,
        get defaultPrevented() {
          return defaultPrevented;
        },
        preventDefault() {
          defaultPrevented = true;
        },
        stopImmediatePropagation() {
          stopped = true;
        },
      };
      for (const fn of [...(listeners.get(type) ?? [])]) {
        fn(event);
        if (stopped) break;
      }
      return event;
    },
  };
}

test('SafeImg and Link default to draggable="false" and allow explicit override', async () => {
  const { SafeImg } = await vite.ssrLoadModule('/src/ui/SafeImg.tsx');
  const { Link, NavLink } = await vite.ssrLoadModule('/src/router/Link.tsx');

  const imgHtml = renderToStaticMarkup(createElement(SafeImg, { src: '/m/img/a', alt: '' }));
  assert.match(imgHtml, /draggable="false"/);

  const linkHtml = renderToStaticMarkup(createElement(Link, { to: '/library' }, 'Library'));
  assert.match(linkHtml, /draggable="false"/);

  const draggableNavHtml = renderToStaticMarkup(
    createElement(NavLink, { to: '/library', draggable: true }, 'Library'),
  );
  assert.match(draggableNavHtml, /draggable="true"/);
});

test('Slider renders data-no-drag and draggable="false"', async () => {
  const { Slider } = await vite.ssrLoadModule('/src/ui/Slider.tsx');
  const html = renderToStaticMarkup(
    createElement(Slider, {
      value: 75,
      ariaLabel: 'Volume',
      onChange: () => {},
    }),
  );
  assert.match(html, /role="slider"/);
  assert.match(html, /draggable="false"/);
  assert.match(html, /data-no-drag=""/);
});

test('installDragGuard suspends ancestor draggable during slider interaction and restores on release', async () => {
  const { installDragGuard } = await vite.ssrLoadModule('/src/core/dragGuard.ts');
  const doc = createFakeBus();
  const win = createFakeBus();
  const dispose = installDragGuard(doc, win);

  try {
    const zoneItem = new FakeElement('div', { draggable: 'true', class: 'zone-item' });
    const volGroup = new FakeElement('div', { class: 'npb-vol-group' }, zoneItem);
    const volSliderWrap = new FakeElement('div', { 'data-no-drag': '' }, volGroup);
    const slider = new FakeElement('div', { role: 'slider', 'data-ui': 'volume' }, volSliderWrap);
    const thumb = new FakeElement('div', { class: 'ui-slider__thumb' }, slider);
    const muteBtn = new FakeElement('button', { class: 'npb-vol-mute' }, volGroup);

    // Pressing on the slider thumb inside a draggable zone-item suspends draggable on the ancestor
    doc.dispatch('pointerdown', thumb);
    assert.equal(zoneItem.getAttribute('draggable'), 'false');

    // Mousedown immediately after pointerdown keeps it suspended
    doc.dispatch('mousedown', thumb);
    assert.equal(zoneItem.getAttribute('draggable'), 'false');

    // Any stray dragstart while dragging slider is prevented
    const blockedDrag = doc.dispatch('dragstart', zoneItem);
    assert.equal(blockedDrag.defaultPrevented, true);

    // Releasing pointer restores draggable="true" on zoneItem
    win.dispatch('pointerup', thumb);
    assert.equal(zoneItem.getAttribute('draggable'), 'true');

    // Dragging the non-slider button in PlayerZones is still allowed
    doc.dispatch('pointerdown', muteBtn);
    assert.equal(zoneItem.getAttribute('draggable'), 'true');
    const allowedDrag = doc.dispatch('dragstart', zoneItem);
    assert.equal(allowedDrag.defaultPrevented, false);
  } finally {
    dispose();
  }
});

test('installDragGuard blocks native drags of links, images, text nodes, and buttons in track rows', async () => {
  const { installDragGuard } = await vite.ssrLoadModule('/src/core/dragGuard.ts');
  const doc = createFakeBus();
  const win = createFakeBus();
  const dispose = installDragGuard(doc, win);

  try {
    const plainLink = new FakeElement('a', { href: '/track/1' });
    const plainImg = new FakeElement('img', { src: '/m/img/1' });
    const textNode = { parentElement: new FakeElement('span') };

    assert.equal(doc.dispatch('dragstart', plainLink).defaultPrevented, true);
    assert.equal(doc.dispatch('dragstart', plainImg).defaultPrevented, true);
    assert.equal(doc.dispatch('dragstart', textNode).defaultPrevented, true);

    // Draggable track row with data-drag-ignore-controls: button click blocked, grip drag allowed
    const trackRow = new FakeElement('div', {
      draggable: 'true',
      'data-drag-ignore-controls': '',
    });
    const grip = new FakeElement('span', { class: 'ui-crow__grip' }, trackRow);
    const playBtn = new FakeElement('button', { type: 'button' }, trackRow);
    const playIcon = new FakeElement('svg', {}, playBtn);

    doc.dispatch('pointerdown', playIcon);
    assert.equal(trackRow.getAttribute('draggable'), 'false');
    assert.equal(doc.dispatch('dragstart', trackRow).defaultPrevented, true);
    win.dispatch('pointerup', playIcon);
    assert.equal(trackRow.getAttribute('draggable'), 'true');

    doc.dispatch('pointerdown', grip);
    assert.equal(trackRow.getAttribute('draggable'), 'true');
    assert.equal(doc.dispatch('dragstart', trackRow).defaultPrevented, false);

    // Draggable NavLink itself (Sidebar) is allowed
    const navLink = new FakeElement('a', { href: '/library', draggable: 'true' });
    doc.dispatch('pointerdown', navLink);
    assert.equal(navLink.getAttribute('draggable'), 'true');
    assert.equal(doc.dispatch('dragstart', navLink).defaultPrevented, false);
  } finally {
    dispose();
  }
});
