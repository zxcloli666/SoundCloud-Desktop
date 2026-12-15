import type { AnchorHTMLAttributes, MouseEvent, ReactNode } from 'react';
import { navigate, useIsRouteActive } from './router';

export type LinkProps = Omit<AnchorHTMLAttributes<HTMLAnchorElement>, 'href'> & {
  to: string;
  children: ReactNode;
};

export function Link({ to, draggable = false, onClick, children, ...rest }: LinkProps) {
  const handleClick = (event: MouseEvent<HTMLAnchorElement>) => {
    onClick?.(event);
    if (
      event.defaultPrevented ||
      event.button !== 0 ||
      event.metaKey ||
      event.ctrlKey ||
      event.shiftKey ||
      event.altKey
    ) {
      return;
    }
    event.preventDefault();
    navigate(to);
  };

  return (
    <a href={to} draggable={draggable} onClick={handleClick} {...rest}>
      {children}
    </a>
  );
}

export type NavLinkProps = Omit<LinkProps, 'className'> & {
  exact?: boolean;
  className?: string | ((active: boolean) => string);
};

export function NavLink({ to, exact = false, className, children, ...rest }: NavLinkProps) {
  const active = useIsRouteActive(to, exact);
  const resolved = typeof className === 'function' ? className(active) : className;

  return (
    <Link to={to} aria-current={active ? 'page' : undefined} className={resolved} {...rest}>
      {children}
    </Link>
  );
}
