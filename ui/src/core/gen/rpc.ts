export type AppInfo = { version: string, os: string, arch: string, };
export type ClientMsg = { "type": "subscribe", keys: Array<string>, } | { "type": "unsubscribe", keys: Array<string>, };
export type EventMsg = { name: string, payload: JsonValue, };
export type JsonValue = number | string | boolean | Array<JsonValue> | { [key in string]: JsonValue } | null;
export type OpenUrl = { url: string, };
export type RpcError = { code: string, message: string, };
export type ServerMsg = { "type": "slice" } & SliceMsg | { "type": "snapshot" } & SnapshotMsg | { "type": "event" } & EventMsg;
export type SetFullscreen = { fullscreen: boolean, };
export type SliceMsg = { key: string, version: number, value: JsonValue, };
export type SnapshotMsg = { keys: Array<string>, slices: Array<SliceMsg>, };

export type Methods = {
  "app.info": { args: null, out: AppInfo };
  "opener.open_url": { args: OpenUrl, out: null };
  "window.close": { args: null, out: null };
  "window.is_fullscreen": { args: null, out: boolean };
  "window.minimize": { args: null, out: null };
  "window.set_fullscreen": { args: SetFullscreen, out: null };
  "window.start_drag": { args: null, out: null };
  "window.toggle_maximize": { args: null, out: null };
};

export type Slices = {
};

export type Families = {
};

export type Events = {
};
