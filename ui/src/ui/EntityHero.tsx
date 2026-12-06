import { type CSSProperties, memo, type ReactNode } from 'react';
import './EntityHero.css';

export type EntityHeroProps = {
  bodyDataUi: 'playlist-hero' | 'album-hero' | 'artist-hero' | 'user-hero' | 'track-hero';
  glow?: readonly string[];
  star?: boolean;
  banner?: ReactNode;
  media: ReactNode;
  badges?: ReactNode;
  title: ReactNode;
  subtitle?: ReactNode;
  meta?: ReactNode;
  actions?: ReactNode;
  extra?: ReactNode;
  aside?: ReactNode;
  footer?: ReactNode;
  className?: string;
};

export const EntityHero = memo(function EntityHero({
  bodyDataUi,
  glow,
  star = false,
  banner,
  media,
  badges,
  title,
  subtitle,
  meta,
  actions,
  extra,
  aside,
  footer,
  className,
}: EntityHeroProps) {
  const lit = Boolean(glow && glow.length > 0);
  const style: CSSProperties | undefined = lit
    ? ({
        ['--lit' as string]: glow?.[0],
        ['--lit-b' as string]: glow?.[1] ?? glow?.[0],
      } as CSSProperties)
    : undefined;
  const cls = ['ui-hero', lit && 'is-lit', star && 'is-star', className].filter(Boolean).join(' ');

  return (
    <div data-ui="hero" data-star={star ? '' : undefined} className={cls} style={style}>
      {banner}
      <div data-ui={bodyDataUi} className="ui-hero__body">
        <div className="ui-hero__media">{media}</div>
        <div className="ui-hero__info">
          {badges && <div className="ui-hero__badges">{badges}</div>}
          <div className="ui-hero__title">{title}</div>
          {subtitle && <div className="ui-hero__sub">{subtitle}</div>}
          {meta && <div className="ui-hero__meta">{meta}</div>}
          {actions && <div className="ui-hero__actions">{actions}</div>}
          {extra && <div className="ui-hero__extra">{extra}</div>}
        </div>
        {aside && <div className="ui-hero__aside">{aside}</div>}
      </div>
      {footer && <div className="ui-hero__footer">{footer}</div>}
    </div>
  );
});
