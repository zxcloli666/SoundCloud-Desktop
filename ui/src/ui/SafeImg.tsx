import { type ComponentPropsWithRef, type ReactNode, useState } from 'react';

export type SafeImgProps = Omit<ComponentPropsWithRef<'img'>, 'src'> & {
  src?: string | null;
  fallback?: ReactNode;
};

export function SafeImg({ src, fallback = null, onError, onLoad, ...rest }: SafeImgProps) {
  const [failedSrc, setFailedSrc] = useState<string | null>(null);

  if (!src || failedSrc === src) {
    return <>{fallback}</>;
  }

  return (
    <img
      {...rest}
      src={src}
      onLoad={(event) => {
        if (failedSrc !== null) setFailedSrc(null);
        onLoad?.(event);
      }}
      onError={(event) => {
        setFailedSrc(src);
        onError?.(event);
      }}
    />
  );
}
