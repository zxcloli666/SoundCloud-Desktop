import { useSyncExternalStore } from 'react';
import type { ClientMsg, JsonValue, ServerMsg, StreamsMsg, WsControl } from './gen/rpc';
import * as store from './store';
import { isPageVisible, subscribeVisibility } from './visibility';

export type ConnectionStatus = 'connected' | 'reconnecting' | 'disconnected';

const RETRY_MIN_MS = 250;
const RETRY_MAX_MS = 5000;

const wanted = new Map<string, number>();
const wantedFamilies = new Set<string>();
const pendingSub = new Set<string>();
const pendingUnsub = new Set<string>();
let flushScheduled = false;
const handlers = new Map<string, Set<(payload: JsonValue) => void>>();
const streamWanted = new Map<string, Set<(buf: ArrayBuffer) => void>>();
const streamIds = new Map<number, string>();
const statusListeners = new Set<() => void>();

function held(key: string): boolean {
  if (wanted.has(key)) return true;
  for (const family of wantedFamilies) {
    if (key.startsWith(family)) return true;
  }
  return false;
}

function flushSubs() {
  flushScheduled = false;
  if (pendingUnsub.size > 0) {
    const keys = [...pendingUnsub];
    pendingUnsub.clear();
    for (const key of keys) store.forget(key, held);
    send({ type: 'unsubscribe', keys });
  }
  if (pendingSub.size > 0) {
    const keys = [...pendingSub];
    pendingSub.clear();
    send({ type: 'subscribe', keys });
  }
}

function scheduleFlush() {
  if (flushScheduled) return;
  flushScheduled = true;
  queueMicrotask(flushSubs);
}

let socket: WebSocket | null = null;
let retries = 0;
let retryTimer: ReturnType<typeof setTimeout> | null = null;
let status: ConnectionStatus = 'reconnecting';
let visibilityBound = false;

function setStatus(next: ConnectionStatus) {
  if (status === next) return;
  status = next;
  for (const listener of statusListeners) listener();
}

function send(message: ClientMsg | WsControl) {
  if (socket?.readyState === WebSocket.OPEN) socket.send(JSON.stringify(message));
}

function surfaceId(): string | undefined {
  if (typeof location === 'undefined') return undefined;
  const raw = new URLSearchParams(location.search).get('surface')?.trim();
  return raw && raw.length > 0 ? raw : undefined;
}

function sendVisibility(visible: boolean) {
  const surface = surfaceId();
  send(surface ? { type: 'visibility', visible, surface } : { type: 'visibility', visible });
}

function bindVisibility() {
  if (visibilityBound) return;
  visibilityBound = true;
  subscribeVisibility((visible) => sendVisibility(visible));
}

function receive(raw: string) {
  const parsed = JSON.parse(raw) as ServerMsg | StreamsMsg;
  if (parsed.type === 'streams') {
    for (const [name, id] of Object.entries(parsed.ids)) streamIds.set(id, name);
    return;
  }
  if (parsed.type === 'snapshot') store.replace(parsed);
  else if (parsed.type === 'slice') store.apply(parsed);
  else for (const handler of handlers.get(parsed.name) ?? []) handler(parsed.payload);
}

function receiveBinary(buf: ArrayBuffer) {
  if (buf.byteLength < 2) return;
  const id = new Uint8Array(buf, 0, 1)[0];
  if (id === undefined) return;
  const name = streamIds.get(id);
  if (!name) return;
  const set = streamWanted.get(name);
  if (!set || set.size === 0) return;
  const payload = buf.slice(1);
  for (const handler of set) handler(payload);
}

function open() {
  if (retryTimer !== null) {
    clearTimeout(retryTimer);
    retryTimer = null;
  }
  const scheme = location.protocol === 'https:' ? 'wss' : 'ws';
  const ws = new WebSocket(`${scheme}://${location.host}/ws`);
  ws.binaryType = 'arraybuffer';
  socket = ws;
  ws.onopen = () => {
    retries = 0;
    streamIds.clear();
    pendingSub.clear();
    pendingUnsub.clear();
    setStatus('connected');
    sendVisibility(isPageVisible());
    if (wanted.size > 0) send({ type: 'subscribe', keys: [...wanted.keys()] });
    if (streamWanted.size > 0) send({ type: 'listen', streams: [...streamWanted.keys()] });
  };
  ws.onmessage = (event) => {
    if (event.data instanceof ArrayBuffer) receiveBinary(event.data);
    else receive(String(event.data));
  };
  ws.onclose = () => {
    if (socket !== ws) return;
    socket = null;
    setStatus(retries >= 2 ? 'disconnected' : 'reconnecting');
    const delay = Math.min(RETRY_MIN_MS * 2 ** retries, RETRY_MAX_MS);
    retries += 1;
    retryTimer = setTimeout(open, delay);
  };
}

export function connect() {
  bindVisibility();
  if (!socket) open();
}

export function reconnect() {
  bindVisibility();
  retries = 0;
  setStatus('reconnecting');
  if (socket) {
    const prev = socket;
    socket = null;
    prev.close();
  }
  open();
}

export function connectionStatus(): ConnectionStatus {
  return status;
}

export function subscribeStatus(listener: () => void): () => void {
  statusListeners.add(listener);
  return () => {
    statusListeners.delete(listener);
  };
}

export function useConnectionStatus(): ConnectionStatus {
  return useSyncExternalStore(subscribeStatus, connectionStatus, connectionStatus);
}

export function hold(key: string): () => void {
  const count = wanted.get(key) ?? 0;
  wanted.set(key, count + 1);
  if (count === 0) {
    if (key.endsWith(':')) wantedFamilies.add(key);
    if (!pendingUnsub.delete(key)) {
      pendingSub.add(key);
      scheduleFlush();
    }
  }
  return () => {
    const left = (wanted.get(key) ?? 1) - 1;
    if (left > 0) {
      wanted.set(key, left);
      return;
    }
    wanted.delete(key);
    wantedFamilies.delete(key);
    if (pendingSub.delete(key)) {
      store.forget(key, held);
    } else {
      pendingUnsub.add(key);
      scheduleFlush();
    }
  };
}

export function onEvent(name: string, handler: (payload: JsonValue) => void): () => void {
  let set = handlers.get(name);
  if (!set) {
    set = new Set();
    handlers.set(name, set);
  }
  set.add(handler);
  const release = hold(name);
  return () => {
    set.delete(handler);
    if (set.size === 0) handlers.delete(name);
    release();
  };
}

export function listenStream(name: string, handler: (buf: ArrayBuffer) => void): () => void {
  let set = streamWanted.get(name);
  const first = !set;
  if (!set) {
    set = new Set();
    streamWanted.set(name, set);
  }
  set.add(handler);
  if (first) send({ type: 'listen', streams: [name] });
  return () => {
    set.delete(handler);
    if (set.size === 0) {
      streamWanted.delete(name);
      send({ type: 'unlisten', streams: [name] });
    }
  };
}
