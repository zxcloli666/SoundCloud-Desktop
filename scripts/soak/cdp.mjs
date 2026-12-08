import { createWriteStream } from 'node:fs';

export function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

export async function waitForPageTarget(port, timeoutMs = 20000) {
  const deadline = Date.now() + timeoutMs;
  const endpoint = `http://127.0.0.1:${port}/json/list`;
  while (Date.now() < deadline) {
    try {
      const res = await fetch(endpoint);
      if (res.ok) {
        const targets = await res.json();
        const page = targets.find(
          (t) => t.type === 'page' && typeof t.webSocketDebuggerUrl === 'string' && !t.url.startsWith('devtools://'),
        );
        if (page) return page;
      }
    } catch {}
    await sleep(200);
  }
  throw new Error(`CDP page target not ready on port ${port}`);
}

export class CdpClient {
  constructor(ws) {
    this.ws = ws;
    this.nextId = 1;
    this.pending = new Map();
    this.listeners = new Map();
    this.closed = false;

    ws.addEventListener('message', (event) => {
      const msg = JSON.parse(String(event.data));
      if (typeof msg.id === 'number') {
        const entry = this.pending.get(msg.id);
        if (!entry) return;
        this.pending.delete(msg.id);
        clearTimeout(entry.timer);
        if (msg.error) {
          entry.reject(new Error(`CDP ${entry.method}: ${msg.error.message}`));
        } else {
          entry.resolve(msg.result ?? {});
        }
        return;
      }
      if (typeof msg.method === 'string') {
        const set = this.listeners.get(msg.method);
        if (!set) return;
        for (const fn of set) fn(msg.params ?? {});
      }
    });

    ws.addEventListener('close', () => {
      this.closed = true;
      for (const [, entry] of this.pending) {
        clearTimeout(entry.timer);
        entry.reject(new Error(`CDP closed during ${entry.method}`));
      }
      this.pending.clear();
    });
  }

  static async connect(wsUrl, timeoutMs = 15000) {
    return new Promise((resolve, reject) => {
      const ws = new WebSocket(wsUrl);
      const timer = setTimeout(() => {
        try {
          ws.close();
        } catch {}
        reject(new Error(`CDP connect timeout: ${wsUrl}`));
      }, timeoutMs);

      ws.addEventListener('open', () => {
        clearTimeout(timer);
        resolve(new CdpClient(ws));
      });
      ws.addEventListener('error', (err) => {
        clearTimeout(timer);
        reject(new Error(`CDP connect failed: ${err?.message ?? 'ws error'}`));
      });
    });
  }

  on(method, fn) {
    let set = this.listeners.get(method);
    if (!set) {
      set = new Set();
      this.listeners.set(method, set);
    }
    set.add(fn);
    return () => set.delete(fn);
  }

  send(method, params = {}, timeoutMs = 30000) {
    if (this.closed) return Promise.reject(new Error(`CDP already closed before ${method}`));
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error(`CDP timeout (${timeoutMs}ms) on ${method}`));
      }, timeoutMs);
      this.pending.set(id, { method, resolve, reject, timer });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }

  async evalJs(expression, awaitPromise = true, timeoutMs = 30000) {
    const res = await this.send(
      'Runtime.evaluate',
      {
        expression,
        returnByValue: true,
        awaitPromise,
      },
      timeoutMs,
    );
    if (res.exceptionDetails) {
      const detail =
        res.exceptionDetails.exception?.description ??
        res.exceptionDetails.text ??
        'eval exception';
      throw new Error(`Runtime.evaluate failed: ${detail}`);
    }
    return res.result?.value;
  }

  async collectMetrics() {
    await this.evalJs(
      `Promise.race([new Promise((r) => requestAnimationFrame(() => r(true))), new Promise((r) => setTimeout(() => r(false), 300))])`,
      true,
      5000,
    ).catch(() => {});
    await this.send('HeapProfiler.collectGarbage', {}, 30000);
    await sleep(150);
    await this.send('HeapProfiler.collectGarbage', {}, 30000);
    const { metrics } = await this.send('Performance.getMetrics', {}, 15000);
    const map = Object.create(null);
    for (const item of metrics ?? []) {
      map[item.name] = item.value;
    }
    const route = await this.evalJs('window.location.pathname', false, 10000).catch(() => '/');
    return {
      route: String(route || '/'),
      jsHeapUsedBytes: Number(map.JSHeapUsedSize ?? 0),
      jsHeapTotalBytes: Number(map.JSHeapTotalSize ?? 0),
      domNodes: Number(map.Nodes ?? 0),
      jsListeners: Number(map.JSEventListeners ?? 0),
      documents: Number(map.Documents ?? 0),
    };
  }

  async takeHeapSnapshot(outPath) {
    const stream = createWriteStream(outPath, { encoding: 'utf8' });
    let writeErr = null;
    stream.on('error', (err) => {
      writeErr = err;
    });
    const unsub = this.on('HeapProfiler.addHeapSnapshotChunk', ({ chunk }) => {
      if (chunk && !writeErr) stream.write(chunk);
    });
    try {
      await this.send('HeapProfiler.collectGarbage', {}, 30000);
      await this.send(
        'HeapProfiler.takeHeapSnapshot',
        { reportProgress: false, treatGlobalObjectsAsRoots: true },
        180000,
      );
    } finally {
      unsub();
      await new Promise((resolve, reject) => {
        stream.end(() => (writeErr ? reject(writeErr) : resolve()));
      });
    }
    return outPath;
  }

  close() {
    this.closed = true;
    try {
      this.ws.close();
    } catch {}
  }
}
