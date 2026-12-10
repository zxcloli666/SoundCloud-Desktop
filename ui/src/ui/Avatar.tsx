import { memo } from 'react';
import { imageProxyUrl } from './media';
import { SafeImg } from './SafeImg';
import './Avatar.css';

export type AvatarProps = {
  src?: string | null;
  alt: string;
  size?: number;
  className?: string;
};

function initialsOf(name: string): string {
  const trimmed = name.trim();
  if (!trimmed) return '?';
  const parts = trimmed.split(/\s+/);
  const first = parts[0]?.[0];
  const second = parts[1]?.[0];
  if (first && second) return `${first}${second}`.toUpperCase();
  return trimmed.slice(0, 2).toUpperCase();
}

export const Avatar = memo(function Avatar({ src, alt, size = 28, className }: AvatarProps) {
  const url = imageProxyUrl(src, 't200x200');
  const style = { width: size, height: size, fontSize: Math.max(9, Math.round(size * 0.38)) };

  return (
    <span
      className={['ui-avatar', className].filter(Boolean).join(' ')}
      style={style}
      data-ui="avatar"
    >
      <SafeImg
        src={url}
        alt={alt}
        decoding="async"
        loading="lazy"
        draggable={false}
        fallback={
          <span className="ui-avatar__fallback" aria-hidden="true">
            {initialsOf(alt)}
          </span>
        }
      />
    </span>
  );
});
