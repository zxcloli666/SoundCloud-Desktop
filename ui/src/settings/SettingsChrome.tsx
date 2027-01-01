import { memo, type ReactNode } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import { ChevronLeftIcon, ChevronRightIcon, SearchIcon } from '../ui';
import type { SettingsCategory, SettingsCategoryId, SettingsPageSpec } from './registry';

export const SettingsNav = memo(function SettingsNav({
  categories,
  active,
  onChange,
  search,
}: {
  categories: SettingsCategory[];
  active: SettingsCategoryId;
  onChange: (id: SettingsCategoryId) => void;
  search: ReactNode;
}) {
  const t = useT();
  const searching = useSlice('ui.settings_search', (s) => Boolean(s?.query.trim()));
  const current = searching ? null : active;
  const main = categories.filter((c) => !c.rare);
  const rare = categories.filter((c) => c.rare);

  const renderItem = (item: SettingsCategory) => {
    const isActive = current === item.id;
    return (
      <button
        key={item.id}
        type="button"
        data-ui="settings-nav-item"
        aria-current={isActive ? 'page' : undefined}
        className="set-nav-item"
        onClick={() => onChange(item.id)}
      >
        <span className="set-nav-icon">{item.icon}</span>
        <span className="set-nav-label">{t(item.labelKey)}</span>
      </button>
    );
  };

  return (
    <aside className="set-rail">
      {search}
      <nav data-ui="settings-nav" className="set-rail-list" aria-label={t('navSettings')}>
        {main.map(renderItem)}
        {rare.length > 0 && <div className="set-rail-gap" />}
        {rare.map(renderItem)}
      </nav>
    </aside>
  );
});

export type MobileSettingsRow = {
  id: string;
  label: string;
  summary?: string;
  icon: ReactNode;
};

export const MobileSettingsList = memo(function MobileSettingsList({
  groups,
  label,
  dataUi,
  onPick,
}: {
  groups: MobileSettingsRow[][];
  label: string;
  dataUi: string;
  onPick: (id: string) => void;
}) {
  return (
    <nav data-ui={dataUi} className="set-mobile-menu" aria-label={label}>
      {groups
        .filter((rows) => rows.length > 0)
        .map((rows, index) => (
          <div key={index} className="set-mobile-group">
            {rows.map((row) => (
              <button
                key={row.id}
                type="button"
                data-ui="settings-nav-item"
                data-settings-id={row.id}
                className="set-mobile-item"
                onClick={() => onPick(row.id)}
              >
                <span className="set-mobile-item__icon">{row.icon}</span>
                <span className="set-mobile-item__text">
                  <span className="set-mobile-item__label">{row.label}</span>
                  {row.summary && <span className="set-mobile-item__sum">{row.summary}</span>}
                </span>
                <span className="set-mobile-item__chev" aria-hidden="true">
                  <ChevronRightIcon size={16} />
                </span>
              </button>
            ))}
          </div>
        ))}
    </nav>
  );
});

export const MobileSettingsBar = memo(function MobileSettingsBar({
  title,
  onBack,
}: {
  title: string;
  onBack: () => void;
}) {
  const t = useT();
  return (
    <header className="set-mobile-bar">
      <button
        type="button"
        data-ui="settings-mobile-back"
        className="set-mobile-back"
        aria-label={t('back')}
        onClick={onBack}
      >
        <ChevronLeftIcon size={20} />
      </button>
      <h1 className="set-mobile-bar__title">{title}</h1>
    </header>
  );
});

export const CategoryHeader = memo(function CategoryHeader({
  category,
}: {
  category: SettingsCategory;
}) {
  const t = useT();
  return (
    <header data-ui="settings-header" className="set-header">
      <span className="set-header__icon">{category.icon}</span>
      <div>
        <h1 className="set-header__title">{t(category.labelKey)}</h1>
        <p className="set-header__sum">{t(category.summaryKey)}</p>
      </div>
    </header>
  );
});

export const SearchHeader = memo(function SearchHeader({ count }: { count: number }) {
  const t = useT();
  return (
    <header data-ui="settings-header" className="set-header">
      <span className="set-header__icon">
        <SearchIcon size={18} />
      </span>
      <div>
        <h1 className="set-header__title">{t('stSearchResults')}</h1>
        <p data-ui="settings-search-count" className="set-header__sum">
          {count}
        </p>
      </div>
    </header>
  );
});

export const PageTabs = memo(function PageTabs({
  pages,
  active,
  onChange,
}: {
  pages: SettingsPageSpec[];
  active: string;
  onChange: (id: string) => void;
}) {
  const t = useT();
  return (
    <div data-ui="settings-tabs" role="tablist" className="set-tabs">
      {pages.map((page) => {
        const selected = page.id === active;
        return (
          <button
            key={page.id}
            type="button"
            role="tab"
            data-ui="settings-tab"
            aria-selected={selected}
            className="set-tab"
            onClick={() => onChange(page.id)}
          >
            {page.icon}
            <span>{t(page.labelKey)}</span>
          </button>
        );
      })}
    </div>
  );
});
