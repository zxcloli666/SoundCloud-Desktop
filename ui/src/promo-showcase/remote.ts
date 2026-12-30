import {
  PROMO_LOCALES,
  type PromoAction,
  type PromoBoxTheme,
  type PromoCopy,
  type PromoEffectKind,
  type PromoLocale,
  type PromoLocaleMap,
  type PromoShowcaseSpec,
  type PromoTheme,
  type PromoVisualKind,
} from './types';

const HEX_COLOR = /^#[0-9a-f]{6}$/i;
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
  if (raw.kind === 'route' && typeof raw.route === 'string' && raw.route.startsWith('/')) {
    return { kind: 'route', route: raw.route };
  }
  if (raw.type === 'route' && raw.target === 'star') {
    return raw.intent === 'gift' ? { kind: 'star-box' } : { kind: 'star-buy' };
  }
  return null;
}

function buildCopyFromRemote(raw: Record<string, unknown>): PromoLocaleMap | null {
  const secondary =
    isRecord(raw.showcase) && isRecord(raw.showcase.secondaryAction)
      ? raw.showcase.secondaryAction
      : null;
  const secondaryLabels = secondary && isRecord(secondary.label) ? secondary.label : null;

  if (isRecord(raw.text)) {
    const map: Partial<Record<PromoLocale, PromoCopy>> = {};
    const actions = Array.isArray(raw.actions) ? raw.actions : [];
    const primaryLabelMap =
      isRecord(actions[0]) && isRecord(actions[0].label) ? actions[0].label : null;
    for (const locale of PROMO_LOCALES) {
      const entry = raw.text[locale];
      if (!isRecord(entry)) continue;
      const title = pickString(entry.title);
      if (!title) continue;
      const primaryCta =
        (primaryLabelMap ? pickString(primaryLabelMap[locale]) : '') ||
        (primaryLabelMap ? pickString(primaryLabelMap.en) : '') ||
        'Open';
      const secondaryCta =
        (secondaryLabels ? pickString(secondaryLabels[locale]) : '') ||
        (secondaryLabels ? pickString(secondaryLabels.en) : '') ||
        undefined;
      map[locale] = {
        badge: pickString(entry.badge),
        title,
        subtitle: pickString(entry.summary) || pickString(entry.body),
        primaryCta,
        secondaryCta,
      };
    }
    const fallback = map.en ?? Object.values(map)[0];
    if (!fallback) return null;
    return { ...map, en: map.en ?? fallback };
  }

  const title = pickString(raw.title);
  if (!title) return null;
  const actionObj = isRecord(raw.action) ? raw.action : null;
  const primaryCta = (actionObj ? pickString(actionObj.label) : '') || 'Open';
  const secondaryCta = secondaryLabels ? pickString(secondaryLabels.en) || undefined : undefined;
  return {
    en: {
      badge: pickString(raw.badge),
      title,
      subtitle: pickString(raw.summary),
      primaryCta,
      secondaryCta,
    },
  };
}

export function parseRemoteShowcase(raw: unknown): PromoShowcaseSpec | null {
  if (!isRecord(raw) || !isRecord(raw.showcase)) return null;
  const id = pickString(raw.id);
  if (!id) return null;
  const copy = buildCopyFromRemote(raw);
  if (!copy) return null;

  const sc = raw.showcase;
  const theme =
    typeof sc.theme === 'string' && THEMES.has(sc.theme as PromoTheme)
      ? (sc.theme as PromoTheme)
      : 'custom';
  const effectRaw = isRecord(sc.effect) ? sc.effect : null;
  const effectKind =
    effectRaw &&
    typeof effectRaw.kind === 'string' &&
    EFFECTS.has(effectRaw.kind as PromoEffectKind)
      ? (effectRaw.kind as PromoEffectKind)
      : 'none';
  const visualRaw = isRecord(sc.visual) ? sc.visual : null;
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

  const win = isRecord(raw.window) ? raw.window : null;
  const startsAt =
    parseTimestamp(win?.from ?? raw.startsAt ?? raw.publishedAt ?? raw.published_at) ?? 0;
  const endsAt = parseTimestamp(win?.until ?? raw.endsAt) ?? Number.MAX_SAFE_INTEGER;
  if (endsAt <= startsAt) return null;

  const actions = Array.isArray(raw.actions) ? raw.actions : [];
  const primaryAction = parseAction(actions[0] ?? raw.action) ?? { kind: 'star-box' };
  const secondaryAction = parseAction(sc.secondaryAction) ?? undefined;
  const styleRaw = isRecord(raw.style) ? raw.style : null;

  return {
    id,
    startsAt,
    endsAt,
    theme,
    accent: typeof sc.accent === 'string' && HEX_COLOR.test(sc.accent) ? sc.accent : undefined,
    bgFrom: typeof sc.bgFrom === 'string' && HEX_COLOR.test(sc.bgFrom) ? sc.bgFrom : undefined,
    bgTo: typeof sc.bgTo === 'string' && HEX_COLOR.test(sc.bgTo) ? sc.bgTo : undefined,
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
    secondaryAction,
    dismissible:
      typeof styleRaw?.dismissible === 'boolean'
        ? styleRaw.dismissible
        : typeof raw.dismissible === 'boolean'
          ? raw.dismissible
          : true,
  };
}
