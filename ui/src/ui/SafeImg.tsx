import { type ComponentPropsWithRef, type ReactNode, useEffect, useState } from 'react';
import { IMAGE_FALLBACK_UPSTREAM, IMAGE_UPSTREAM } from './media';

const RETRY_DELAYS_MS = [400, 1200, 2500];

function implicitFallback(src: string | null): string | null {
  if (!src) return null;
  const prefix = `${IMAGE_UPSTREAM}/x-target/`;
  if (!src.startsWith(prefix)) return null;
  return `${IMAGE_FALLBACK_UPSTREAM}/x-target/${src.slice(prefix.length)}`;
}

type LoadState = {
  key: string | null;
  sourceIndex: number;
  attempt: number;
  failed: boolean;
};

export type SafeImgProps = Omit<ComponentPropsWithRef<'img'>, 'src'> & {
  src?: string | null;
  fallbackSrc?: string | null;
  fallback?: ReactNode;
};

export function SafeImg({
  src,
  fallbackSrc,
  fallback = null,
  draggable = false,
  onError,
  onLoad,
  ...rest
}: SafeImgProps) {
  const primary = src ?? null;
  const sources = [primary, fallbackSrc ?? null, implicitFallback(primary)].filter(
    (value, index, list): value is string => Boolean(value) && list.indexOf(value) === index,
  );
  const [state, setState] = useState<LoadState>({
    key: null,
    sourceIndex: 0,
    attempt: 0,
    failed: false,
  });
  const sourceIndex = state.key === primary ? Math.min(state.sourceIndex, sources.length - 1) : 0;
  const attempt = state.key === primary ? state.attempt : 0;
  const failed = state.key === primary && state.failed;
  const current = sources[sourceIndex] ?? null;

  const lastSource = sourceIndex >= sources.length - 1;

  useEffect(() => {
    if (!current || !failed || !lastSource || attempt >= RETRY_DELAYS_MS.length) return;
    const delay = RETRY_DELAYS_MS[attempt] ?? RETRY_DELAYS_MS[RETRY_DELAYS_MS.length - 1];
    const timer = setTimeout(() => {
      setState((prev) =>
        prev.key === primary && prev.failed
          ? { ...prev, attempt: prev.attempt + 1, failed: false }
          : prev,
      );
    }, delay);
    return () => clearTimeout(timer);
  }, [current, primary, failed, attempt, lastSource]);

  if (!current || failed) {
    return <>{fallback}</>;
  }

  return (
    <img
      {...rest}
      draggable={draggable}
      src={current}
      onLoad={(event) => {
        if (failed || state.key !== primary || state.sourceIndex !== sourceIndex) {
          setState((prev) => ({
            key: primary,
            sourceIndex: prev.key === primary ? prev.sourceIndex : sourceIndex,
            attempt: 0,
            failed: false,
          }));
        }
        onLoad?.(event);
      }}
      onError={(event) => {
        onError?.(event);
        if (sourceIndex + 1 < sources.length) {
          setState({ key: primary, sourceIndex: sourceIndex + 1, attempt: 0, failed: false });
          return;
        }
        setState({ key: primary, sourceIndex, attempt, failed: true });
      }}
    />
  );
}
