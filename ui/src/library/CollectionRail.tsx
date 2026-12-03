import { memo, type ReactNode } from 'react';
import { useT } from '../i18n';
import { Link } from '../router';
import { ChevronRightIcon, formatCount, Shelf } from '../ui';
import './CollectionRail.css';

export const CollectionRail = memo(function CollectionRail({
  icon,
  title,
  count,
  to,
  children,
}: {
  icon: ReactNode;
  title: string;
  count?: number | null;
  to: string;
  children: ReactNode;
}) {
  const t = useT();

  return (
    <section className="lib-rail">
      <div className="lib-rail__head">
        <span className="lib-rail__icon" aria-hidden="true">
          {icon}
        </span>
        <h2 className="lib-rail__title">{title}</h2>
        {count != null && count > 0 && (
          <span className="lib-rail__count">{formatCount(count)}</span>
        )}
        <span className="lib-rail__spacer" />
        <Link to={to} className="lib-rail__more">
          {t('homeSeeAll')}
          <ChevronRightIcon size={14} />
        </Link>
      </div>
      <Shelf gap={16} prevLabel={t('homeScrollPrev')} nextLabel={t('homeScrollNext')}>
        {children}
      </Shelf>
    </section>
  );
});
