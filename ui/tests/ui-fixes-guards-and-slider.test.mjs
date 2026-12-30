import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { createUiVite } from './harness.mjs';

let vite;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

test('context menu guard blocks generic targets and keeps editable inputs and selected text', async () => {
  const { installContextMenuGuard, isEditableContextTarget } = await vite.ssrLoadModule(
    '/src/core/contextMenuGuard.ts',
  );

  assert.equal(isEditableContextTarget({ tagName: 'DIV' }), false);
  assert.equal(isEditableContextTarget({ tagName: 'BUTTON' }), false);
  assert.equal(isEditableContextTarget({ tagName: 'INPUT', type: 'checkbox' }), false);
  assert.equal(isEditableContextTarget({ tagName: 'INPUT', type: 'range' }), false);
  assert.equal(isEditableContextTarget({ tagName: 'INPUT', type: 'text' }), true);
  assert.equal(isEditableContextTarget({ tagName: 'INPUT', type: 'search' }), true);
  assert.equal(isEditableContextTarget({ tagName: 'TEXTAREA' }), true);
  assert.equal(isEditableContextTarget({ tagName: 'DIV', isContentEditable: true }), true);

  let listener = null;
  let selection = null;
  const fakeWin = {
    getSelection: () => selection,
    addEventListener(type, fn) {
      if (type === 'contextmenu') listener = fn;
    },
    removeEventListener(type, fn) {
      if (type === 'contextmenu' && listener === fn) listener = null;
    },
  };

  const cleanup = installContextMenuGuard(fakeWin);
  assert.ok(listener);

  const fire = (target, clientX = 10, clientY = 10, alreadyPrevented = false) => {
    let prevented = alreadyPrevented;
    listener({
      target,
      clientX,
      clientY,
      get defaultPrevented() {
        return prevented;
      },
      preventDefault() {
        prevented = true;
      },
    });
    return prevented;
  };

  assert.equal(fire({ tagName: 'DIV' }), true);
  assert.equal(fire({ tagName: 'INPUT', type: 'text' }), false);
  assert.equal(fire({ tagName: 'TEXTAREA' }), false);

  selection = {
    isCollapsed: false,
    rangeCount: 1,
    toString: () => 'selected lyrics',
    getRangeAt: () => ({
      getClientRects: () => [{ left: 100, right: 220, top: 50, bottom: 70 }],
    }),
  };
  assert.equal(fire({ tagName: 'SPAN' }, 150, 60), false);
  assert.equal(fire({ tagName: 'DIV' }, 10, 10), true);

  cleanup();
  assert.equal(listener, null);
});

test('slider snapValue does not trap fractional playback speed ranges at 1.0', async () => {
  const { snapValue } = await vite.ssrLoadModule('/src/ui/Slider.tsx');

  const rate = (raw) => snapValue(raw, 0.5, 2.0, 0.05, [1.0], 0.03, false);
  assert.equal(rate(0.5), 0.5);
  assert.equal(rate(0.75), 0.75);
  assert.equal(rate(0.95), 0.95);
  assert.equal(rate(0.98), 1.0);
  assert.equal(rate(1.02), 1.0);
  assert.equal(rate(1.05), 1.05);
  assert.equal(rate(1.5), 1.5);
  assert.equal(rate(2.0), 2.0);

  const vol = (raw) => snapValue(raw, 0, 150, 1, [50, 100], 3, false);
  assert.equal(vol(52), 50);
  assert.equal(vol(98), 100);
  assert.equal(vol(96), 96);
  assert.equal(vol(125), 125);
});

test('home layout metadata gives activity and shelf distinct localized labels across all locales', async () => {
  const { layoutItemMeta } = await vite.ssrLoadModule('/src/settings/appearance/layoutItems.tsx');
  const activity = layoutItemMeta('home', 'activity');
  const shelf = layoutItemMeta('home', 'shelf');
  assert.equal(activity.label, 'apHomeActivity');
  assert.equal(shelf.label, 'apHomeShelf');

  const locales = ['ar', 'de', 'en', 'es', 'fr', 'ko', 'pt', 'ru', 'tr', 'uk', 'zh'];
  for (const lang of locales) {
    const mod = await vite.ssrLoadModule(`/src/i18n/locales/settings/appearance/${lang}.ts`);
    const dict = Object.values(mod)[0];
    assert.ok(dict.apHomeActivity, `${lang} missing apHomeActivity`);
    assert.ok(dict.apHomeShelf, `${lang} missing apHomeShelf`);
    assert.notEqual(
      dict.apHomeActivity,
      dict.apHomeShelf,
      `${lang} has duplicate activity/shelf label`,
    );
  }
});

test('volume icon and slider share wheel steps and release listeners on unmount', async () => {
  const { bindSliderWheel } = await vite.ssrLoadModule('/src/ui/sliderWheel.ts');
  const icon = new EventTarget();
  const slider = new EventTarget();
  const steps = [];
  const release = bindSliderWheel(slider, icon, (n) => steps.push(n));
  const send = (target, fields) =>
    target.dispatchEvent(Object.assign(new Event('wheel', { cancelable: true }), fields));
  assert.equal(send(icon, { deltaY: -120 }), false);
  assert.equal(send(slider, { deltaY: 120 }), false);
  assert.equal(send(icon, { deltaX: 120, shiftKey: true }), false);
  assert.equal(send(icon, { deltaY: -120, ctrlKey: true }), true);
  assert.equal(send(icon, { deltaY: -120, metaKey: true }), true);
  release();
  assert.equal(send(icon, { deltaY: 120 }), true);
  assert.equal(send(slider, { deltaY: -120 }), true);
  assert.deepEqual(steps, [5, -5, 1]);
});
