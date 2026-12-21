import assert from 'node:assert/strict';
import test from 'node:test';
import { createUiVite } from './harness.mjs';

class FakeHTMLElement {
  constructor(tag = 'DIV') {
    this.tagName = tag;
    this.isContentEditable = false;
    this.disabled = false;
    this.readOnly = false;
    this.value = '';
    this.focused = false;
    this._inDock = false;
  }

  focus() {
    this.focused = true;
    globalThis.document.activeElement = this;
  }

  closest(selector) {
    if (selector === '[data-ui="chat-dock"]' && this._inDock) return this;
    return null;
  }
}

class FakeHTMLInputElement extends FakeHTMLElement {
  constructor() {
    super('INPUT');
  }
}

class FakeHTMLTextAreaElement extends FakeHTMLElement {
  constructor() {
    super('TEXTAREA');
  }
}

function makeEvent(overrides = {}) {
  let stopped = false;
  return {
    key: 'k',
    code: 'KeyK',
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    defaultPrevented: false,
    isComposing: false,
    target: new FakeHTMLElement('BUTTON'),
    stopImmediatePropagation() {
      stopped = true;
    },
    get stopped() {
      return stopped;
    },
    ...overrides,
  };
}

test('routeKeyToDock redirects printable keys to mini-chat composer without breaking search or modals', async () => {
  const vite = await createUiVite();
  try {
    globalThis.HTMLElement = FakeHTMLElement;
    globalThis.HTMLInputElement = FakeHTMLInputElement;
    globalThis.HTMLTextAreaElement = FakeHTMLTextAreaElement;

    const composer = new FakeHTMLTextAreaElement();
    composer._inDock = true;
    let overlayOpen = false;
    let dockOpen = true;

    globalThis.document.activeElement = new FakeHTMLElement('BUTTON');
    globalThis.document.querySelector = (selector) => {
      if (selector.includes('chat-composer-input')) return dockOpen ? composer : null;
      if (selector.includes('role="dialog"')) return overlayOpen ? new FakeHTMLElement() : null;
      return null;
    };

    const { routeKeyToDock, focusIfDockComposer } =
      await vite.ssrLoadModule('/src/chat/dockFocus.ts');

    const cyrillic = makeEvent({ key: 'л', code: 'KeyK' });
    assert.equal(routeKeyToDock(cyrillic), true);
    assert.equal(cyrillic.stopped, true);
    assert.equal(globalThis.document.activeElement, composer);

    const searchInput = new FakeHTMLInputElement();
    globalThis.document.activeElement = searchInput;
    const searchEvent = makeEvent({ key: 'm', target: searchInput });
    assert.equal(routeKeyToDock(searchEvent), false);
    assert.equal(searchEvent.stopped, false);
    assert.equal(globalThis.document.activeElement, searchInput);

    globalThis.document.activeElement = new FakeHTMLElement('BUTTON');
    const cmdK = makeEvent({ key: 'k', metaKey: true });
    assert.equal(routeKeyToDock(cmdK), false);
    assert.equal(cmdK.stopped, false);

    const space = makeEvent({ key: ' ', code: 'Space' });
    assert.equal(routeKeyToDock(space), false);

    const emptyBackspace = makeEvent({ key: 'Backspace', code: 'Backspace' });
    assert.equal(routeKeyToDock(emptyBackspace), false);

    composer.value = 'прив';
    const draftBackspace = makeEvent({ key: 'Backspace', code: 'Backspace' });
    assert.equal(routeKeyToDock(draftBackspace), true);
    assert.equal(draftBackspace.stopped, true);

    globalThis.document.activeElement = new FakeHTMLElement('BUTTON');
    overlayOpen = true;
    const blocked = makeEvent({ key: 'a', code: 'KeyA' });
    assert.equal(routeKeyToDock(blocked), false);
    assert.equal(focusIfDockComposer(composer), false);

    overlayOpen = false;
    assert.equal(focusIfDockComposer(composer), true);
    assert.equal(globalThis.document.activeElement, composer);

    dockOpen = false;
    globalThis.document.activeElement = new FakeHTMLElement('BUTTON');
    const closedEvent = makeEvent({ key: 'k' });
    assert.equal(routeKeyToDock(closedEvent), false);
  } finally {
    await vite.close();
  }
});
