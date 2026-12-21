import type { RecapCardAspect, RecapCardTemplate, RecapData } from '../../core/gen/rpc';
import { type CardLabels, type CardLayout, cardDimensions } from './cardChrome';
import { renderEraStripCard } from './templates/eraStripCard';
import { renderPassportCard } from './templates/passportCard';
import { renderSonicMapCard } from './templates/sonicMapCard';
import { renderSoundTwinCard } from './templates/soundTwinCard';
import { renderTopFiveCard } from './templates/topFiveCard';

export { type CardLabels, cardDimensions } from './cardChrome';

export async function renderRecapCard(
  canvas: HTMLCanvasElement,
  data: RecapData,
  template: RecapCardTemplate,
  aspect: RecapCardAspect,
  labels: CardLabels,
  isCancelled?: () => boolean,
): Promise<void> {
  const [w, h] = cardDimensions(aspect);
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  const pad = Math.round(Math.min(w, h) * 0.072);
  const topY = pad + 78;
  const bottomY = h - pad - 66;
  const layout: CardLayout = {
    w,
    h,
    pad,
    hue: data.archetype.accent_hue || 20,
    isWide: aspect === 'wide16x9',
    isPortrait4x5: aspect === 'portrait4x5',
    topY,
    bottomY,
    contentH: bottomY - topY,
    contentW: w - pad * 2,
  };

  if (template === 'passport') {
    await renderPassportCard(ctx, data, labels, layout, isCancelled);
    return;
  }
  if (template === 'top_five') {
    await renderTopFiveCard(ctx, data, labels, layout, isCancelled);
    return;
  }
  if (template === 'sonic_map') {
    await renderSonicMapCard(ctx, data, labels, layout, isCancelled);
    return;
  }
  if (template === 'era_strip') {
    await renderEraStripCard(ctx, data, labels, layout, isCancelled);
    return;
  }
  await renderSoundTwinCard(ctx, data, labels, layout, isCancelled);
}
