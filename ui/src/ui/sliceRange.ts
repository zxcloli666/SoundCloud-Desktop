export function sliceRange(
  offset: number,
  viewport: number,
  total: number,
  stride: number,
  overscan: number,
) {
  if (total <= 0 || stride <= 0) return { start: 0, end: 0 };
  const extent = Math.max(viewport, stride);
  const position = Math.max(0, Math.min(offset, total * stride - extent));
  const start = Math.max(0, Math.floor(position / stride) - overscan);
  const end = Math.min(total, Math.ceil((position + extent) / stride) + overscan);
  return { start, end };
}
