(() => {
  const nativePost = (() => {
    if (window !== window.top) return null;
    try {
      if (
        window.chrome &&
        window.chrome.webview &&
        typeof window.chrome.webview.postMessage === "function"
      ) {
        return window.chrome.webview.postMessage.bind(window.chrome.webview);
      }
    } catch (_) {}
    try {
      if (
        window.webkit &&
        window.webkit.messageHandlers &&
        window.webkit.messageHandlers.ipc &&
        typeof window.webkit.messageHandlers.ipc.postMessage === "function"
      ) {
        return window.webkit.messageHandlers.ipc.postMessage.bind(
          window.webkit.messageHandlers.ipc
        );
      }
    } catch (_) {}
    try {
      if (window.ipc && typeof window.ipc.postMessage === "function") {
        return window.ipc.postMessage.bind(window.ipc);
      }
    } catch (_) {}
    return null;
  })();

  const hideProperty = (parent, parentKey, hiddenKey) => {
    try {
      const target = parent[parentKey];
      if (!target || !(hiddenKey in target)) return;
      let removed = false;
      try {
        removed = delete target[hiddenKey] && !(hiddenKey in target);
      } catch (_) {}
      if (removed) return;

      const clone = {};
      let kept = 0;
      for (const key of Object.getOwnPropertyNames(target)) {
        if (key === hiddenKey) continue;
        const desc = Object.getOwnPropertyDescriptor(target, key);
        if (desc) {
          Object.defineProperty(clone, key, desc);
          kept += 1;
        }
      }
      if (kept === 0 && parentKey === "webkit") {
        try {
          if (delete parent[parentKey]) return;
        } catch (_) {}
        Object.defineProperty(parent, parentKey, {
          value: undefined,
          writable: true,
          enumerable: false,
          configurable: true,
        });
        return;
      }
      Object.defineProperty(parent, parentKey, {
        value: clone,
        writable: true,
        enumerable: true,
        configurable: true,
      });
    } catch (_) {}
  };

  hideProperty(window, "chrome", "webview");
  hideProperty(window, "webkit", "messageHandlers");
  try {
    if ("ipc" in window) delete window.ipc;
  } catch (_) {}

  if (window !== window.top) return;

  const post = (payload) => {
    if (!nativePost) return;
    try {
      nativePost(JSON.stringify(payload));
    } catch (_) {}
  };

  window.addEventListener("message", (event) => {
    try {
      let obj = null;
      if (typeof event.data === "string") {
        try {
          const parsed = JSON.parse(event.data);
          if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
            obj = parsed;
          }
        } catch (_) {}
      } else if (
        event.data &&
        typeof event.data === "object" &&
        !Array.isArray(event.data)
      ) {
        obj = event.data;
      }
      if (obj) {
        const flat = {};
        const keys = Object.keys(obj).slice(0, 64);
        for (const k of keys) {
          const v = obj[k];
          if (typeof v === "string") {
            flat[k] = v.length > 16384 ? v.slice(0, 16384) : v;
          } else if (typeof v === "number" || typeof v === "boolean") {
            flat[k] = v;
          }
        }
        post({
          kind: "post_message",
          origin: String(event.origin || ""),
          payload: flat,
        });
      }
    } catch (_) {}
  });

  window.addEventListener("__BRIDGE_EVENT__", async (event) => {
    if (!event || typeof event.detail !== "object" || !event.detail) return;
    event.preventDefault();
    const { id, req } = event.detail;
    const controller = new AbortController();
    const timeoutMs =
      typeof req.timeout_ms === "number" && req.timeout_ms > 0
        ? req.timeout_ms
        : 20000;
    const timer = setTimeout(() => controller.abort(), timeoutMs);
    try {
      const headers = new Headers();
      if (Array.isArray(req.headers)) {
        for (const pair of req.headers) {
          if (Array.isArray(pair) && pair.length === 2) {
            headers.append(String(pair[0]), String(pair[1]));
          }
        }
      }
      const init = {
        method: req.method || "GET",
        headers,
        credentials: "include",
        redirect: "manual",
        signal: controller.signal,
      };
      if (
        req.body !== null &&
        req.body !== undefined &&
        init.method !== "GET" &&
        init.method !== "HEAD"
      ) {
        init.body = req.body;
      }
      const res = await fetch(req.url, init);
      const body = await res.text();
      const outHeaders = [];
      res.headers.forEach((value, key) => {
        if (key.toLowerCase() !== "set-cookie") {
          outHeaders.push([key, value]);
        }
      });
      post({
        kind: "fetch_result",
        id,
        status: res.status,
        headers: outHeaders,
        body,
        error: null,
      });
    } catch (err) {
      post({
        kind: "fetch_result",
        id,
        status: 0,
        headers: [],
        body: "",
        error: String(err && err.message ? err.message : err),
      });
    } finally {
      clearTimeout(timer);
    }
  });
})();
