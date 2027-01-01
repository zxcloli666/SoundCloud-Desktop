import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  rpc,
  useBackHandler,
  useCapabilities,
  useMobileUi,
  usePlatform,
  useSlice,
  watchSlice,
} from '../core';
import type { SettingsSearchHit } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { consumePendingSettingsSection, subscribeOpenSettings } from './openSettings';
import {
  findPlace,
  pagesOf,
  SETTINGS_CATEGORIES,
  type SettingsCategory,
  type SettingsCategoryId,
  type SettingsPageSpec,
} from './registry';
import {
  CategoryHeader,
  MobileSettingsBar,
  MobileSettingsList,
  PageTabs,
  SettingsNav,
} from './SettingsChrome';
import {
  activatePointer,
  revealHit,
  type SearchPaneHandle,
  SettingsSearchPane,
} from './SettingsSearch';
import { SearchField, type SearchFieldHandle } from './SettingsSearchField';
import './settings.css';
import './settings-controls.css';
import './settings-chips.css';
import './settings-cards.css';
import './settings-parity.css';
import './settings-integrations.css';
import './appearance/appearance.css';
import './appearance/appearance-catalog.css';
import './appearance/appearance-look.css';
import './appearance/appearance-wallpaper.css';
import './appearance/appearance-layout.css';

type MobilePane =
  | { kind: 'list' }
  | { kind: 'pages'; categoryId: SettingsCategoryId }
  | { kind: 'detail'; categoryId: SettingsCategoryId; pageId: string };

function detailPane(category: SettingsCategory, page: SettingsPageSpec): MobilePane {
  return { kind: 'detail', categoryId: category.id, pageId: page.id };
}

const SettingsBodySlot = memo(function SettingsBodySlot({
  category,
  page,
  pages,
  onOpenTarget,
  mobile = false,
}: {
  category: SettingsCategory;
  page: SettingsPageSpec;
  pages: SettingsPageSpec[];
  onOpenTarget: (id: string) => void;
  mobile?: boolean;
}) {
  const searching = useSlice('ui.settings_search', (s) => Boolean(s?.query.trim()));
  if (searching) return null;
  const Body = page.Body;
  return (
    <ProfileScope id={`settings-body-${page.id}`}>
      {!mobile && <CategoryHeader category={category} />}
      {!mobile && pages.length > 1 && (
        <PageTabs pages={pages} active={page.id} onChange={onOpenTarget} />
      )}
      <div key={page.id} className="set-stack">
        <Body />
      </div>
    </ProfileScope>
  );
});

export const SettingsPage = memo(function SettingsPage() {
  const chatShown = useSlice('ui.chat_shell', (s) => s?.settings_shown ?? false);
  const platform = usePlatform();
  const caps = useCapabilities();
  const mobile = useMobileUi();
  const t = useT();
  const searching = useSlice('ui.settings_search', (s) => Boolean(s?.query.trim()));

  const categories = useMemo(
    () =>
      SETTINGS_CATEGORIES.filter(
        (item) =>
          (item.id !== 'chats' || (chatShown && caps.chats)) &&
          (item.id !== 'voice' || (!platform.mobile && caps.voice)),
      ),
    [chatShown, platform.mobile, caps.chats, caps.voice],
  );

  const initialPending = useRef<string | null>(consumePendingSettingsSection());
  const [target, setTarget] = useState<string>(() => initialPending.current ?? 'general');
  const [mobilePane, setMobilePane] = useState<MobilePane>(() => {
    const pending = initialPending.current;
    if (!pending) return { kind: 'list' };
    const hit = findPlace(categories, pending);
    return hit ? detailPane(hit.category, hit.page) : { kind: 'list' };
  });
  const [sectionReady, setSectionReady] = useState<boolean>(() => initialPending.current !== null);
  const userPicked = useRef(initialPending.current !== null);
  const lastPage = useRef(new Map<string, string>());
  const fieldRef = useRef<SearchFieldHandle | null>(null);
  const paneRef = useRef<SearchPaneHandle | null>(null);

  useEffect(() => {
    if (userPicked.current) return;
    let stop: (() => void) | null = null;
    stop = watchSlice('ui.route', (route) => {
      if (route === undefined) return;
      if (!userPicked.current && route.pathname === '/settings' && route.settings_section) {
        const hit = findPlace(categories, route.settings_section);
        if (hit) {
          setTarget(route.settings_section);
          setMobilePane(detailPane(hit.category, hit.page));
        }
      }
      setSectionReady(true);
      stop?.();
      stop = null;
    });
    return () => {
      stop?.();
    };
  }, [categories]);

  const resolved = findPlace(categories, target) ?? {
    category: categories[0]!,
    page: pagesOf(categories[0]!)[0]!,
  };
  const { category, page } = resolved;
  const pages = useMemo(() => pagesOf(category), [category]);

  useEffect(() => {
    void rpc('ui.settings_mount', { active: true, page: page.id }).catch(() => {});
    return () => {
      void rpc('ui.settings_mount', { active: false, page: null }).catch(() => {});
    };
  }, [page.id]);

  useEffect(() => {
    if (!sectionReady) return;
    const section = mobile && mobilePane.kind === 'list' ? null : category.id;
    void rpc('ui.set_settings_section', { section }).catch(() => {});
  }, [category.id, mobile, mobilePane.kind, sectionReady]);

  useEffect(() => {
    return () => {
      void rpc('ui.set_settings_section', { section: null }).catch(() => {});
    };
  }, []);

  const openTarget = useCallback(
    (id: string) => {
      userPicked.current = true;
      setSectionReady(true);
      const hit = findPlace(categories, id);
      if (hit) {
        lastPage.current.set(hit.category.id, hit.page.id);
        setMobilePane(detailPane(hit.category, hit.page));
      }
      setTarget(id);
      const main = document.querySelector('[data-ui="main"]');
      if (main) main.scrollTop = 0;
    },
    [categories],
  );

  const clearSearch = useCallback(() => {
    fieldRef.current?.clear();
  }, []);

  const openMobileCategory = useCallback(
    (id: string) => {
      clearSearch();
      userPicked.current = true;
      setSectionReady(true);
      const category = categories.find((item) => item.id === id);
      if (!category) return;
      const pages = pagesOf(category);
      if ('pages' in category && pages.length > 1) {
        setTarget(category.id);
        setMobilePane({ kind: 'pages', categoryId: category.id });
      } else {
        const page = pages[0];
        if (!page) return;
        lastPage.current.set(category.id, page.id);
        setTarget(page.id === category.id ? category.id : page.id);
        setMobilePane(detailPane(category, page));
      }
      const main = document.querySelector('[data-ui="main"]');
      if (main) main.scrollTop = 0;
    },
    [categories, clearSearch],
  );

  const openMobilePage = useCallback(
    (id: string) => {
      clearSearch();
      openTarget(id);
    },
    [clearSearch, openTarget],
  );

  const mobileBack = useCallback(() => {
    if (searching) {
      clearSearch();
      return;
    }
    setMobilePane((current) => {
      if (current.kind === 'detail') {
        const category = categories.find((item) => item.id === current.categoryId);
        if (category && 'pages' in category && category.pages.length > 1) {
          return { kind: 'pages', categoryId: category.id };
        }
        return { kind: 'list' };
      }
      if (current.kind === 'pages') return { kind: 'list' };
      return current;
    });
    const main = document.querySelector('[data-ui="main"]');
    if (main) main.scrollTop = 0;
  }, [categories, clearSearch, searching]);

  useBackHandler(mobile && (searching || mobilePane.kind !== 'list'), mobileBack);

  useEffect(() => {
    const apply = (section: string) => {
      if (!findPlace(categories, section)) return;
      clearSearch();
      openTarget(section);
    };
    const pending = consumePendingSettingsSection();
    if (pending) apply(pending);
    return subscribeOpenSettings(apply);
  }, [categories, clearSearch, openTarget]);

  const onNavChange = useCallback(
    (id: SettingsCategoryId) => {
      clearSearch();
      openTarget(lastPage.current.get(id) ?? id);
    },
    [clearSearch, openTarget],
  );

  const chooseHit = useCallback(
    (hit: SettingsSearchHit) => {
      if (hit.kind === 'pointer') {
        activatePointer(hit);
        return;
      }
      clearSearch();
      openTarget(hit.category);
      if (hit.kind !== 'section') revealHit(hit);
    },
    [clearSearch, openTarget],
  );

  const searchNode = useMemo(() => <SearchField fieldRef={fieldRef} paneRef={paneRef} />, []);
  const pagesCategory =
    mobilePane.kind === 'pages'
      ? (categories.find((item) => item.id === mobilePane.categoryId) ?? null)
      : null;
  const categoryRows = (items: SettingsCategory[]) =>
    items.map((item) => ({
      id: item.id,
      icon: item.icon,
      label: t(item.labelKey),
      summary: t(item.summaryKey),
    }));

  const desktop = (
    <div className="set-layout">
      <ProfileScope id="settings-nav">
        <SettingsNav
          categories={categories}
          active={category.id}
          onChange={onNavChange}
          search={searchNode}
        />
      </ProfileScope>

      <div className="set-content">
        <ProfileScope id="settings-search">
          <SettingsSearchPane paneRef={paneRef} onChoose={chooseHit} onClear={clearSearch} />
        </ProfileScope>
        <SettingsBodySlot category={category} page={page} pages={pages} onOpenTarget={openTarget} />
      </div>
    </div>
  );

  const mobileView =
    searching || mobilePane.kind === 'list' ? (
      <div
        data-ui="settings-mobile"
        data-view={searching ? 'search' : 'list'}
        className="set-mobile"
      >
        <div className="set-mobile-head">
          <h1 className="set-mobile-title">{t('navSettings')}</h1>
        </div>
        <div className="set-mobile-search">{searchNode}</div>
        {searching ? (
          <div className="set-content set-mobile-results">
            <ProfileScope id="settings-search">
              <SettingsSearchPane paneRef={paneRef} onChoose={chooseHit} onClear={clearSearch} />
            </ProfileScope>
          </div>
        ) : (
          <MobileSettingsList
            dataUi="settings-mobile-menu"
            label={t('navSettings')}
            onPick={openMobileCategory}
            groups={[
              categoryRows(categories.filter((item) => !item.rare)),
              categoryRows(categories.filter((item) => item.rare)),
            ]}
          />
        )}
      </div>
    ) : pagesCategory ? (
      <div data-ui="settings-mobile" data-view="pages" className="set-mobile">
        <MobileSettingsBar title={t(pagesCategory.labelKey)} onBack={mobileBack} />
        <p className="set-mobile-lead">{t(pagesCategory.summaryKey)}</p>
        <MobileSettingsList
          dataUi="settings-mobile-pages"
          label={t(pagesCategory.labelKey)}
          onPick={openMobilePage}
          groups={[
            pagesOf(pagesCategory).map((item) => ({
              id: item.id,
              icon: item.icon,
              label: t(item.labelKey),
            })),
          ]}
        />
      </div>
    ) : (
      <div data-ui="settings-mobile" data-view="detail" className="set-mobile">
        <MobileSettingsBar title={t(page.labelKey)} onBack={mobileBack} />
        <div className="set-content">
          <SettingsBodySlot
            category={category}
            page={page}
            pages={pages}
            onOpenTarget={openTarget}
            mobile
          />
        </div>
      </div>
    );

  return (
    <div data-ui="page" data-page="settings">
      <div className="set-wrap">{mobile ? mobileView : desktop}</div>
    </div>
  );
});
