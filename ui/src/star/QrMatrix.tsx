import { memo, useMemo } from 'react';
import type { PayQrMatrix } from '../core/gen/rpc';
import { SafeImg } from '../ui';

const PNG_PREFIX = 'data:image/png;base64,';

export const QrBox = memo(function QrBox({
  matrix,
  png,
  size = 184,
}: {
  matrix: PayQrMatrix | null | undefined;
  png?: string | null;
  size?: number;
}) {
  const path = useMemo(() => {
    if (!matrix || matrix.size === 0) return '';
    const n = matrix.size;
    const parts: string[] = [];
    for (let y = 0; y < n; y++) {
      let x = 0;
      while (x < n) {
        if (matrix.dark[y * n + x]) {
          const start = x;
          while (x < n && matrix.dark[y * n + x]) x++;
          parts.push(`M${start} ${y}h${x - start}v1h-${x - start}z`);
        } else {
          x++;
        }
      }
    }
    return parts.join('');
  }, [matrix]);

  const safePng = png?.startsWith(PNG_PREFIX) ? png : null;

  if (!safePng && !matrix) {
    return (
      <div className="sp-qr sp-qr--empty" style={{ width: size + 24, height: size + 24 }}>
        <span className="sp-spinner" />
      </div>
    );
  }

  const svgFallback = matrix ? (
    <svg
      width={size}
      height={size}
      viewBox={`-2 -2 ${matrix.size + 4} ${matrix.size + 4}`}
      shapeRendering="crispEdges"
      aria-hidden="true"
    >
      <path d={path} fill="#111114" />
    </svg>
  ) : null;

  return (
    <div className="sp-qr" style={{ width: size + 24, height: size + 24 }}>
      <SafeImg
        src={safePng}
        alt=""
        width={size}
        height={size}
        draggable={false}
        fallback={svgFallback}
      />
    </div>
  );
});
