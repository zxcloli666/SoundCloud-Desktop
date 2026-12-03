import { useSyncExternalStore } from 'react';
import type { ClientMsg, JsonValue, ServerMsg } from './gen/rpc';
import * as store from './store';

export type ConnectionStatus = 'connected' | 'reconnecting' | 'disconnected';

const RETRY_MIN_MS = 250;
const RETRY_MAX_MS = 5000;

const wanted = new Map<string, number>();
const handlers = new Map<string, Set<(payload: JsonValue) => void>>();
const statusListeners = new Set<() => void>();

let socket: WebSocket | null = null;
let retries = 0;
let retryTimer: ReturnType<typeof setTimeout> | null = null;
let status: ConnectionStatus = 'reconnecting';

function setStatus(next: ConnectionStatus) {
  if (status === next) return;
  status = next;
  for (const listener of statusListeners) listener();
}

function send(message: ClientMsg) {
  if (socket?.readyState === WebSocket.OPEN) socket.send(JSON.stringify(message));
}

function receive(raw: string) {
  const message: ServerMsg = JSON.parse(raw);
  if (message.type === 'snapshot') store.replace(message);
  else if (message.type === 'slice') store.apply(message);
  else for (const handler of handlers.get(message.name) ?? []) handler(message.payload);
}

function open() {
  if (retryTimer !== null) {
    clearTimeout(retryTimer);
    retryTimer = null;
  }
  const scheme = location.protocol === 'https:' ? 'wss' : 'ws';
  const ws = new WebSocket(`${scheme}://${location.host}/ws`);
  socket = ws;
  ws.onopen = () => {
    retries = 0;
    setStatus('connected');
    if (wanted.size > 0) send({ type: 'subscribe', keys: [...wanted.keys()] });
  };
  ws.onmessage = (event) => receive(String(event.data));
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
  if (!socket) open();
}

export function reconnect() {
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
  if (count === 0) send({ type: 'subscribe', keys: [key] });
  return () => {
    const left = (wanted.get(key) ?? 1) - 1;
    if (left > 0) {
      wanted.set(key, left);
      return;
    }
    wanted.delete(key);
    send({ type: 'unsubscribe', keys: [key] });
    store.forget(key);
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
