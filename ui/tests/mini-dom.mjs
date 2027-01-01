class MiniNode {
  constructor(nodeType, ownerDocument) {
    this.nodeType = nodeType;
    this.ownerDocument = ownerDocument;
    this.parentNode = null;
    this.childNodes = [];
  }

  get firstChild() {
    return this.childNodes[0] ?? null;
  }

  get lastChild() {
    return this.childNodes[this.childNodes.length - 1] ?? null;
  }

  get children() {
    return this.childNodes.filter((child) => child.nodeType === 1);
  }

  get childElementCount() {
    return this.children.length;
  }

  get nextSibling() {
    const parent = this.parentNode;
    if (!parent) return null;
    const index = parent.childNodes.indexOf(this);
    return parent.childNodes[index + 1] ?? null;
  }

  get previousSibling() {
    const parent = this.parentNode;
    if (!parent) return null;
    const index = parent.childNodes.indexOf(this);
    return index > 0 ? parent.childNodes[index - 1] : null;
  }

  appendChild(child) {
    return this.insertBefore(child, null);
  }

  insertBefore(child, before) {
    if (child.parentNode) child.parentNode.removeChild(child);
    child.parentNode = this;
    if (before == null) {
      this.childNodes.push(child);
    } else {
      const index = this.childNodes.indexOf(before);
      if (index < 0) this.childNodes.push(child);
      else this.childNodes.splice(index, 0, child);
    }
    return child;
  }

  removeChild(child) {
    const index = this.childNodes.indexOf(child);
    if (index >= 0) this.childNodes.splice(index, 1);
    child.parentNode = null;
    return child;
  }

  replaceChild(next, previous) {
    this.insertBefore(next, previous);
    this.removeChild(previous);
    return previous;
  }

  get textContent() {
    if (this.nodeType === 3) return this.nodeValue;
    return this.childNodes.map((child) => child.textContent).join('');
  }

  set textContent(value) {
    if (this.nodeType === 3) {
      this.nodeValue = String(value ?? '');
      return;
    }
    this.childNodes = [];
    if (value != null && value !== '') {
      this.appendChild(this.ownerDocument.createTextNode(String(value)));
    }
  }
}

class MiniElement extends MiniNode {
  constructor(tag, ownerDocument) {
    super(1, ownerDocument);
    this.tagName = tag.toUpperCase();
    this.nodeName = this.tagName;
    this.namespaceURI = 'http://www.w3.org/1999/xhtml';
    this.attributes = new Map();
    this.listeners = new Map();
    this.dataset = {};
    this.style = {
      setProperty(name, value) {
        this[name] = value;
      },
      removeProperty(name) {
        delete this[name];
      },
    };
    this.capturedPointers = new Set();
  }

  get id() {
    return this.attributes.get('id') ?? '';
  }

  set id(value) {
    this.attributes.set('id', String(value));
  }

  get classList() {
    const classes = () => new Set(this.className.split(/\s+/).filter(Boolean));
    return {
      contains: (name) => classes().has(name),
      add: (...names) => {
        const next = classes();
        for (const name of names) next.add(name);
        this.className = [...next].join(' ');
      },
      remove: (...names) => {
        const next = classes();
        for (const name of names) next.delete(name);
        this.className = [...next].join(' ');
      },
      toggle: (name, force) => {
        const next = classes();
        const on = force === undefined ? !next.has(name) : Boolean(force);
        if (on) next.add(name);
        else next.delete(name);
        this.className = [...next].join(' ');
        return on;
      },
    };
  }

  get className() {
    return this.attributes.get('class') ?? '';
  }

  set className(value) {
    this.attributes.set('class', String(value));
  }

  setAttribute(name, value) {
    this.attributes.set(name, String(value));
  }

  getAttribute(name) {
    return this.attributes.get(name) ?? null;
  }

  hasAttribute(name) {
    return this.attributes.has(name);
  }

  removeAttribute(name) {
    this.attributes.delete(name);
  }

  addEventListener(type, listener, options) {
    const capture = typeof options === 'boolean' ? options : Boolean(options?.capture);
    const list = this.listeners.get(type) ?? [];
    list.push({ listener, capture });
    this.listeners.set(type, list);
  }

  removeEventListener(type, listener, options) {
    const capture = typeof options === 'boolean' ? options : Boolean(options?.capture);
    const list = this.listeners.get(type) ?? [];
    this.listeners.set(
      type,
      list.filter((item) => item.listener !== listener || item.capture !== capture),
    );
  }

  dispatchEvent(event) {
    const path = [];
    for (let node = this; node; node = node.parentNode) path.push(node);
    event.target = this;
    for (const node of [...path].reverse()) {
      if (event._stopped) break;
      this._invoke(node, event, true);
    }
    if (!event._stopped) this._invoke(this, event, false);
    if (event.bubbles && !event._stopped) {
      for (const node of path.slice(1)) {
        if (event._stopped) break;
        this._invoke(node, event, false);
      }
    }
    event.currentTarget = null;
    event.eventPhase = 0;
    return !event.defaultPrevented;
  }

  _invoke(node, event, capture) {
    const listeners = node.listeners;
    if (!listeners) return;
    const list = listeners.get(event.type) ?? [];
    event.currentTarget = node;
    event.eventPhase = capture ? 1 : 2;
    for (const item of [...list]) {
      if (event._immediateStopped) break;
      if (item.capture === capture) item.listener.call(node, event);
    }
  }

  matches(selector) {
    return selector.split(',').some((part) => {
      const token = part.trim();
      if (!token) return false;
      if (token.startsWith('.')) {
        return this.className.split(/\s+/).includes(token.slice(1));
      }
      if (token.startsWith('#')) return this.id === token.slice(1);
      const attribute = token.match(/^\[([^=\]]+)(?:="([^"]*)")?\]$/);
      if (attribute) {
        const [, name, value] = attribute;
        if (!this.hasAttribute(name)) return false;
        return value === undefined || this.getAttribute(name) === value;
      }
      return this.tagName.toLowerCase() === token.toLowerCase();
    });
  }

  closest(selector) {
    for (let node = this; node && node.nodeType === 1; node = node.parentNode) {
      if (node.matches(selector)) return node;
    }
    return null;
  }

  setPointerCapture(pointerId) {
    this.capturedPointers.add(pointerId);
  }

  hasPointerCapture(pointerId) {
    return this.capturedPointers.has(pointerId);
  }

  releasePointerCapture(pointerId) {
    this.capturedPointers.delete(pointerId);
  }

  getBoundingClientRect() {
    return { left: 0, top: 0, right: 0, bottom: 0, width: 0, height: 0 };
  }

  canPlayType() {
    return '';
  }

  querySelectorAll(selector) {
    const out = [];
    const visit = (node) => {
      for (const child of node.childNodes) {
        if (child.nodeType !== 1) continue;
        if (child.matches?.(selector)) out.push(child);
        visit(child);
      }
    };
    visit(this);
    return out;
  }

  querySelector(selector) {
    return this.querySelectorAll(selector)[0] ?? null;
  }

  remove() {
    this.parentNode?.removeChild(this);
  }

  focus() {}
  blur() {}
}

class MiniDocument extends MiniNode {
  constructor() {
    super(9, null);
    this.ownerDocument = this;
    this.documentElement = this.createElement('html');
    this.body = this.createElement('body');
    this.documentElement.appendChild(this.body);
    this.appendChild(this.documentElement);
    this.listeners = new Map();
    this.visibilityState = 'visible';
    this.activeElement = this.body;
  }

  createElement(tag) {
    return new MiniElement(tag, this);
  }

  createElementNS(_namespace, tag) {
    return new MiniElement(tag, this);
  }

  createTextNode(text) {
    const node = new MiniNode(3, this);
    node.nodeValue = String(text);
    return node;
  }

  createComment(text) {
    const node = new MiniNode(8, this);
    node.nodeValue = String(text);
    return node;
  }

  addEventListener(type, listener, options) {
    const capture = typeof options === 'boolean' ? options : Boolean(options?.capture);
    const list = this.listeners.get(type) ?? [];
    list.push({ listener, capture });
    this.listeners.set(type, list);
  }

  removeEventListener(type, listener, options) {
    const capture = typeof options === 'boolean' ? options : Boolean(options?.capture);
    const list = this.listeners.get(type) ?? [];
    this.listeners.set(
      type,
      list.filter((item) => item.listener !== listener || item.capture !== capture),
    );
  }

  getElementById(id) {
    const visit = (node) => {
      for (const child of node.childNodes) {
        if (child.nodeType === 1) {
          if (child.getAttribute('id') === id) return child;
          const nested = visit(child);
          if (nested) return nested;
        }
      }
      return null;
    };
    return visit(this);
  }
}

export class MiniEvent {
  constructor(type, init = {}) {
    this.type = type;
    this.bubbles = Boolean(init.bubbles);
    this.cancelable = Boolean(init.cancelable);
    this.defaultPrevented = false;
    this.target = null;
    this.currentTarget = null;
    this.eventPhase = 0;
    this.isTrusted = false;
    this.timeStamp = Date.now();
    this._stopped = false;
    this._immediateStopped = false;
    for (const [key, value] of Object.entries(init)) {
      if (key !== 'bubbles' && key !== 'cancelable') this[key] = value;
    }
  }

  preventDefault() {
    if (this.cancelable) this.defaultPrevented = true;
  }

  stopPropagation() {
    this._stopped = true;
  }

  stopImmediatePropagation() {
    this._stopped = true;
    this._immediateStopped = true;
  }
}

export function installMiniDom() {
  if (globalThis.__miniDomReady) return globalThis.document;
  const document = new MiniDocument();
  const storage = new Map();
  const windowObject = globalThis;
  const noop = () => {};

  globalThis.document = document;
  globalThis.window = windowObject;
  globalThis.HTMLElement = MiniElement;
  globalThis.HTMLIFrameElement = class extends MiniElement {};
  globalThis.Element = MiniElement;
  globalThis.Node = MiniNode;
  globalThis.Document = MiniDocument;
  globalThis.Event = MiniEvent;
  globalThis.CustomEvent = MiniEvent;
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  globalThis.getComputedStyle = () => ({
    getPropertyValue: () => '',
  });
  if (typeof globalThis.requestAnimationFrame !== 'function') {
    globalThis.requestAnimationFrame = (callback) => setTimeout(() => callback(Date.now()), 0);
    globalThis.cancelAnimationFrame = (id) => clearTimeout(id);
  }

  Object.assign(document, { defaultView: windowObject, compatMode: 'CSS1Compat' });
  windowObject.document = document;
  windowObject.Node = MiniNode;
  windowObject.Element = MiniElement;
  windowObject.HTMLElement = MiniElement;
  windowObject.Event = MiniEvent;
  windowObject.CustomEvent = MiniEvent;
  windowObject.location = {
    pathname: '/',
    search: '',
    hash: '',
    href: 'http://127.0.0.1/',
  };
  windowObject.history = {
    state: null,
    pushState: noop,
    replaceState: noop,
    back: noop,
    forward: noop,
  };
  windowObject.localStorage = {
    getItem: (key) => storage.get(key) ?? null,
    setItem: (key, value) => storage.set(key, String(value)),
    removeItem: (key) => storage.delete(key),
  };
  windowObject.matchMedia = () => ({
    matches: false,
    addEventListener: noop,
    removeEventListener: noop,
  });
  windowObject.addEventListener = noop;
  windowObject.removeEventListener = noop;
  windowObject.dispatchEvent = () => true;
  windowObject.getComputedStyle = globalThis.getComputedStyle;
  windowObject.__miniDomReady = true;
  return document;
}

export function findElement(root, predicate) {
  for (const child of root.childNodes ?? []) {
    if (child.nodeType === 1 && predicate(child)) return child;
    const nested = findElement(child, predicate);
    if (nested) return nested;
  }
  return null;
}

export function findTag(root, tag) {
  const wanted = tag.toUpperCase();
  return findElement(root, (element) => element.tagName === wanted);
}

export function dispatchMiniEvent(type, init = {}) {
  return new MiniEvent(type, init);
}
