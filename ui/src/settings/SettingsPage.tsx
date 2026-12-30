import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { rpc, useCapabilities, usePlatform, useSlice, watchSlice } from '../core';
import type { SettingsSearchHit } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { consumePendingSettingsSection, subscribeOpenSettings } from './openSettings';
import {
  findPlace,
  pagesOf,
  SETTINGS_CATEGORIES,
  type SettingsCategory,
  type SettingsCategoryId,
  type SettingsPageSpec,
} from './registry';
import { CategoryHeader, PageTabs, SettingsNav } from './SettingsChrome';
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

const SettingsBodySlot = memo(function SettingsBodySlot({
  category,
  page,
  pages,
  onOpenTarget,
}: {
  category: SettingsCategory;
  page: SettingsPageSpec;
  pages: SettingsPageSpec[];
  onOpenTarget: (id: string) => void;
}) {
  const searching = useSlice('ui.settings_search', (s) => Boolean(s?.query.trim()));
  if (searching) return null;
  const Body = page.Body;
  return (
    <ProfileScope id={`settings-body-${page.id}`}>
      <CategoryHeader category={category} />
      {pages.length > 1 && <PageTabs pages={pages} active={page.id} onChange={onOpenTarget} />}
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
      if (
        !userPicked.current &&
        route.settings_section &&
        findPlace(categories, route.settings_section)
      ) {
        setTarget(route.settings_section);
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
    void rpc('ui.set_settings_section', { section: category.id }).catch(() => {});
  }, [category.id, sectionReady]);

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
      if (hit) lastPage.current.set(hit.category.id, hit.page.id);
      setTarget(id);
      const main = document.querySelector('[data-ui="main"]');
      if (main) main.scrollTop = 0;
    },
    [categories],
  );

  const clearSearch = useCallback(() => {
    fieldRef.current?.clear();
  }, []);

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

  return (
    <div data-ui="page" data-page="settings">
      <div className="set-wrap">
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
            <SettingsBodySlot
              category={category}
              page={page}
              pages={pages}
              onOpenTarget={openTarget}
            />
          </div>
        </div>
      </div>
    </div>
  );
});
