(() => {
  if (window !== window.top) return;
  if (window.__scdMobileSyncFetch) return;
  const post = (payload) => {
    try {
      window.ipc.postMessage(JSON.stringify(payload));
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
      } else if (event.data && typeof event.data === "object" && !Array.isArray(event.data)) {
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
  window.__scdMobileSyncFetch = async (id, req) => {
    const controller = new AbortController();
    const timeoutMs = typeof req.timeout_ms === "number" && req.timeout_ms > 0 ? req.timeout_ms : 20000;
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
      if (req.body !== null && req.body !== undefined && init.method !== "GET" && init.method !== "HEAD") {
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
  };
})();
