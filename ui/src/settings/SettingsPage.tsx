import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { SettingsSearchHit } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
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
  const chatEnabled = useSlice('chat.config', (c) => c?.enabled ?? false);
  const chatPhase = useSlice('chat.status', (s) => s?.phase ?? null);
  const chatShown = chatEnabled || chatPhase === 'ready' || chatPhase === 'starting';

  const categories = useMemo(
    () =>
      chatShown ? SETTINGS_CATEGORIES : SETTINGS_CATEGORIES.filter((item) => item.id !== 'chats'),
    [chatShown],
  );

  const routeSection = useSlice('ui.route', (r) => r?.settingsSection ?? null);
  const [target, setTarget] = useState<string>(() => routeSection ?? 'general');
  const lastPage = useRef(new Map<string, string>());
  const fieldRef = useRef<SearchFieldHandle | null>(null);
  const paneRef = useRef<SearchPaneHandle | null>(null);

  useEffect(() => {
    if (routeSection && findPlace(categories, routeSection)) {
      setTarget(routeSection);
    }
  }, [routeSection, categories]);

  const resolved = findPlace(categories, target) ?? {
    category: categories[0]!,
    page: pagesOf(categories[0]!)[0]!,
  };
  const { category, page } = resolved;
  const pages = useMemo(() => pagesOf(category), [category]);

  useEffect(() => {
    void rpc('ui.settings_mount', { active: true, page: page.id }).catch(() => {});
    void rpc('ui.set_route', { pathname: '/settings', settingsSection: category.id }).catch(
      () => {},
    );
    return () => {
      void rpc('ui.settings_mount', { active: false, page: null }).catch(() => {});
    };
  }, [page.id, category.id]);

  const openTarget = useCallback(
    (id: string) => {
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
