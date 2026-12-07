import type { InterfaceFont } from '../core/gen/rpc';

const LOADERS: Partial<Record<InterfaceFont, () => Promise<unknown>>> = {
  inter: () => import('./fonts/inter.css'),
  manrope: () => import('./fonts/manrope.css'),
  onest: () => import('./fonts/onest.css'),
  golos: () => import('./fonts/golos.css'),
  montserrat: () => import('./fonts/montserrat.css'),
  rubik: () => import('./fonts/rubik.css'),
  nunito: () => import('./fonts/nunito.css'),
  raleway: () => import('./fonts/raleway.css'),
  comfortaa: () => import('./fonts/comfortaa.css'),
};

const loaded = new Map<InterfaceFont, Promise<unknown>>();

export function loadBundledFont(font: InterfaceFont | string | null | undefined): Promise<unknown> {
  if (!font) return Promise.resolve();
  const key = font as InterfaceFont;
  const loader = LOADERS[key];
  if (!loader) return Promise.resolve();
  let pending = loaded.get(key);
  if (!pending) {
    pending = loader().catch(() => undefined);
    loaded.set(key, pending);
  }
  return pending;
}

export function loadAllBundledFonts(): Promise<unknown> {
  return Promise.all(
    (Object.keys(LOADERS) as InterfaceFont[]).map((font) => loadBundledFont(font)),
  );
}
