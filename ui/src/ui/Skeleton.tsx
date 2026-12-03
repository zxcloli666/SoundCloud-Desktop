import type { CSSProperties } from 'react';
import './Skeleton.css';

export type SkeletonProps = {
  width?: number | string;
  height?: number | string;
  radius?: number | string;
  circle?: boolean;
  className?: string;
};

export function Skeleton({ width, height, radius, circle = false, className }: SkeletonProps) {
  const style: CSSProperties = {
    width,
    height,
    borderRadius: circle ? '50%' : radius,
  };
  return (
    <span
      className={['ui-skeleton', className].filter(Boolean).join(' ')}
      style={style}
      data-ui="skeleton"
      aria-hidden="true"
    />
  );
}
