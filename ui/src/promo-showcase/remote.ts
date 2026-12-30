import {
  PROMO_LOCALES,
  type PromoAction,
  type PromoBoxTheme,
  type PromoCopy,
  type PromoEffectKind,
  type PromoLocale,
  type PromoLocaleMap,
  type PromoShowcaseSpec,
  type PromoTarget,
  type PromoTheme,
  type PromoVisualKind,
} from './types';

const HEX_COLOR = /^#[0-9a-f]{6}$/i;
const SEMVER = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;
const SAFE_ROUTE = /^\/(?!\/)[A-Za-z0-9/_?=&-]{0,127}$/;
const THEMES = new Set<PromoTheme>(['newyear', 'sale', 'spring', 'cyber', 'gold', 'custom']);
const EFFECTS = new Set<PromoEffectKind>(['snow', 'confetti', 'sparks', 'petals', 'stars', 'none']);
const VISUALS = new Set<PromoVisualKind>(['star-box-3d', 'none']);
const BOX_THEMES = new Set<PromoBoxTheme>(['newyear', 'pink_y2k', 'noir_gold', 'cyber']);

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function pickString(value: unknown): string {
  return typeof value === 'string' ? value.trim() : '';
}

function parseTimestamp(value: unknown): number | null {
  if (typeof value === 'number' && Number.isFinite(value)) {
    return value > 1e12 ? Math.floor(value / 1000) : Math.floor(value);
  }
  if (typeof value === 'string') {
    const ms = Date.parse(value);
    if (Number.isFinite(ms)) return Math.floor(ms / 1000);
  }
  return null;
}

function parseAction(raw: unknown): PromoAction | null {
  if (!isRecord(raw)) return null;
  if (raw.kind === 'star-box' || raw.kind === 'star-buy') {
    return { kind: raw.kind };
  }
  if (raw.kind === 'route' && typeof raw.route === 'string' && SAFE_ROUTE.test(raw.route)) {
    return { kind: 'route', route: raw.route };
  }
  return null;
}

function parseCopy(raw: unknown): PromoLocaleMap | null {
  if (!isRecord(raw)) return null;
  const map: Partial<Record<PromoLocale, PromoCopy>> = {};
  for (const locale of PROMO_LOCALES) {
    const entry = raw[locale];
    if (!isRecord(entry)) continue;
    const title = pickString(entry.title);
    const primaryCta = pickString(entry.primaryCta);
    if (!title || !primaryCta) continue;
    const secondaryCta = pickString(entry.secondaryCta) || undefined;
    map[locale] = {
      badge: pickString(entry.badge),
      title,
      subtitle: pickString(entry.subtitle),
      primaryCta,
      secondaryCta,
    };
  }
  const fallback = map.en ?? Object.values(map)[0];
  if (!fallback) return null;
  return { ...map, en: map.en ?? fallback };
}

function parseTarget(raw: unknown): PromoTarget | undefined {
  if (!isRecord(raw)) return undefined;
  const minAppVersion =
    typeof raw.minAppVersion === 'string' && SEMVER.test(raw.minAppVersion)
      ? raw.minAppVersion
      : undefined;
  const starOnly = typeof raw.starOnly === 'boolean' ? raw.starOnly : undefined;
  const nonStarOnly = typeof raw.nonStarOnly === 'boolean' ? raw.nonStarOnly : undefined;
  if (!minAppVersion && starOnly === undefined && nonStarOnly === undefined) return undefined;
  return { minAppVersion, starOnly, nonStarOnly };
}

export function parseRemotePromoCampaign(raw: unknown): PromoShowcaseSpec | null {
  if (!isRecord(raw)) return null;
  const id = pickString(raw.id);
  if (!id) return null;
  const copy = parseCopy(raw.copy);
  if (!copy) return null;
  const primaryAction = parseAction(raw.primaryAction);
  if (!primaryAction) return null;

  const win = isRecord(raw.window) ? raw.window : null;
  const startsAt = parseTimestamp(win?.from) ?? 0;
  const endsAt = parseTimestamp(win?.until);
  if (endsAt === null || endsAt <= startsAt) return null;

  const theme =
    typeof raw.theme === 'string' && THEMES.has(raw.theme as PromoTheme)
      ? (raw.theme as PromoTheme)
      : 'custom';
  const effectRaw = isRecord(raw.effect) ? raw.effect : null;
  const effectKind =
    effectRaw &&
    typeof effectRaw.kind === 'string' &&
    EFFECTS.has(effectRaw.kind as PromoEffectKind)
      ? (effectRaw.kind as PromoEffectKind)
      : 'none';
  const visualRaw = isRecord(raw.visual) ? raw.visual : null;
  const visualKind =
    visualRaw &&
    typeof visualRaw.kind === 'string' &&
    VISUALS.has(visualRaw.kind as PromoVisualKind)
      ? (visualRaw.kind as PromoVisualKind)
      : 'none';
  const boxTheme =
    visualRaw &&
    typeof visualRaw.boxTheme === 'string' &&
    BOX_THEMES.has(visualRaw.boxTheme as PromoBoxTheme)
      ? (visualRaw.boxTheme as PromoBoxTheme)
      : 'newyear';

  return {
    id,
    priority: typeof raw.priority === 'number' && Number.isFinite(raw.priority) ? raw.priority : 0,
    startsAt,
    endsAt,
    theme,
    accent: typeof raw.accent === 'string' && HEX_COLOR.test(raw.accent) ? raw.accent : undefined,
    bgFrom: typeof raw.bgFrom === 'string' && HEX_COLOR.test(raw.bgFrom) ? raw.bgFrom : undefined,
    bgTo: typeof raw.bgTo === 'string' && HEX_COLOR.test(raw.bgTo) ? raw.bgTo : undefined,
    effect: {
      kind: effectKind,
      density: typeof effectRaw?.density === 'number' ? effectRaw.density : undefined,
      speed: typeof effectRaw?.speed === 'number' ? effectRaw.speed : undefined,
      wind: typeof effectRaw?.wind === 'number' ? effectRaw.wind : undefined,
      tint:
        typeof effectRaw?.tint === 'string' && HEX_COLOR.test(effectRaw.tint)
          ? effectRaw.tint
          : undefined,
    },
    visual: {
      kind: visualKind,
      boxTheme,
      interactive3d: typeof visualRaw?.interactive3d === 'boolean' ? visualRaw.interactive3d : true,
    },
    copy,
    primaryAction,
    secondaryAction: parseAction(raw.secondaryAction) ?? undefined,
    dismissible: typeof raw.dismissible === 'boolean' ? raw.dismissible : true,
    target: parseTarget(raw.target),
  };
}

export function parseRemotePromoList(rawList: unknown): PromoShowcaseSpec[] {
  if (!Array.isArray(rawList)) return [];
  const specs: PromoShowcaseSpec[] = [];
  for (const item of rawList) {
    const parsed = parseRemotePromoCampaign(item);
    if (parsed) specs.push(parsed);
  }
  specs.sort((a, b) => (b.priority ?? 0) - (a.priority ?? 0) || a.id.localeCompare(b.id));
  return specs;
}
