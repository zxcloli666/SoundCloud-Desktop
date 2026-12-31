import { memo, useCallback, useEffect, useMemo, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { HOTKEY_ACTIONS } from '../settings/general/hotkeysActions';
import { openSettings } from '../settings/openSettings';
import {
  Button,
  CloseIcon,
  CompassIcon,
  GlobeIcon,
  HotkeyCaps,
  IconButton,
  KeyboardIcon,
  LayoutGridIcon,
  Modal,
  PlayIcon,
  SearchIcon,
  Switch,
} from '../ui';
import {
  EditableRowView,
  FIXED_SHORTCUTS,
  FixedRowView,
  matchesShortcutRow,
  ShortcutCard,
} from './KeybindingsCards';
import {
  comboToCaps,
  eventToLocalCombo,
  LOCAL_HOTKEYS,
  resolveLocalHotkey,
  setRecordingLocalHotkey,
} from './localHotkeys';
import './KeybindingsModal.css';

export const KeybindingsModal = memo(function KeybindingsModal() {
  const t = useT();
  const open = useSlice('ui.shell', (s) => s?.shortcuts_open ?? false);
  const globalEnabled = useSlice('settings.desktop', (s) => s?.global_hotkeys_enabled ?? false);
  const globalHotkeys = useSlice('settings.desktop', (s) => s?.global_hotkeys);
  const disableLocal = useSlice('settings.desktop', (s) => s?.disable_local_hotkeys ?? false);
  const localHotkeys = useSlice('settings.desktop', (s) => s?.local_hotkeys);
  const [query, setQuery] = useState('');
  const [recordingId, setRecordingId] = useState<string | null>(null);

  const patchLocal = useCallback((next: Record<string, string>) => {
    void rpc('settings.desktop_patch', { local_hotkeys: next }).catch(() => {});
  }, []);

  useEffect(() => {
    setRecordingLocalHotkey(recordingId !== null);
    if (!recordingId) return;
    const onKey = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.code === 'Escape') {
        setRecordingId(null);
        return;
      }
      if (e.code === 'Backspace' || e.code === 'Delete') {
        patchLocal({ ...(localHotkeys ?? {}), [recordingId]: '' });
        setRecordingId(null);
        return;
      }
      const combo = eventToLocalCombo(e);
      if (!combo) return;
      patchLocal({ ...(localHotkeys ?? {}), [recordingId]: combo });
      setRecordingId(null);
    };
    window.addEventListener('keydown', onKey, true);
    return () => {
      window.removeEventListener('keydown', onKey, true);
      setRecordingLocalHotkey(false);
    };
  }, [recordingId, localHotkeys, patchLocal]);

  const close = () => {
    setRecordingId(null);
    setQuery('');
    void rpc('ui.set_shortcuts_open', { open: false }).catch(() => {});
  };

  const openGlobalSettings = () => {
    close();
    openSettings('general');
  };

  const onClearBinding = useCallback(
    (id: string) => {
      patchLocal({ ...(localHotkeys ?? {}), [id]: '' });
    },
    [localHotkeys, patchLocal],
  );

  const q = query.trim().toLowerCase();
  const hasCustom = Boolean(localHotkeys && Object.keys(localHotkeys).length > 0);

  const filterLocal = useCallback(
    (group: 'playback' | 'navigation' | 'panels') =>
      LOCAL_HOTKEYS.filter(
        (r) =>
          r.group === group &&
          matchesShortcutRow(
            q,
            t(r.label),
            comboToCaps(resolveLocalHotkey(r, localHotkeys)).join(' '),
          ),
      ),
    [q, t, localHotkeys],
  );

  const filterFixed = useCallback(
    (group: 'navigation' | 'panels') =>
      FIXED_SHORTCUTS.filter(
        (r) =>
          r.group === group &&
          matchesShortcutRow(q, t(r.label), r.combos.map((c) => c.join(' ')).join(' ')),
      ),
    [q, t],
  );

  const playback = useMemo(() => filterLocal('playback'), [filterLocal]);
  const navLocal = useMemo(() => filterLocal('navigation'), [filterLocal]);
  const navFixed = useMemo(() => filterFixed('navigation'), [filterFixed]);
  const panelsLocal = useMemo(() => filterLocal('panels'), [filterLocal]);
  const panelsFixed = useMemo(() => filterFixed('panels'), [filterFixed]);

  const globals = useMemo(() => {
    if (!globalEnabled || !globalHotkeys) return [];
    return HOTKEY_ACTIONS.filter((item) => {
      const value = globalHotkeys[item.id];
      return Boolean(value) && matchesShortcutRow(q, t(item.labelKey), value);
    });
  }, [globalEnabled, globalHotkeys, q, t]);

  const hasLeft = playback.length > 0 || navLocal.length > 0 || navFixed.length > 0;
  const hasRight = panelsLocal.length > 0 || panelsFixed.length > 0;
  const hasAny = hasLeft || hasRight || globals.length > 0;
  const singleCol = (hasLeft ? 1 : 0) + (hasRight ? 1 : 0) === 1;

  const renderLocalRows = (defs: typeof LOCAL_HOTKEYS) =>
    defs.map((def) => (
      <EditableRowView
        key={def.id}
        def={def}
        label={t(def.label)}
        combo={resolveLocalHotkey(def, localHotkeys)}
        recording={recordingId === def.id}
        disabled={disableLocal}
        onStartRecord={setRecordingId}
        onClear={onClearBinding}
      />
    ));

  return (
    <Modal open={open} bare width={800} closeLabel={t('close')} onClose={close}>
      <div className="kb-modal">
        <header className="kb-head">
          <div className="kb-head__lead">
            <span className="kb-head__badge" aria-hidden="true">
              <KeyboardIcon size={18} />
            </span>
            <div className="kb-head__titles">
              <h2 className="kb-head__title">{t('kbTitle')}</h2>
              <p className="kb-head__sub">{t('kbClickToRebind')}</p>
            </div>
          </div>
          <div className="kb-filter">
            <span className="kb-filter__icon" aria-hidden="true">
              <SearchIcon size={13} />
            </span>
            <input
              type="text"
              value={query}
              placeholder={t('kbSearchPlaceholder')}
              aria-label={t('kbSearchPlaceholder')}
              spellCheck={false}
              className="kb-filter__input"
              onChange={(e) => setQuery(e.target.value)}
            />
            {query && (
              <button
                type="button"
                className="kb-filter__clear"
                aria-label={t('clear')}
                onClick={() => setQuery('')}
              >
                <CloseIcon size={10} />
              </button>
            )}
          </div>
          <IconButton
            variant="ghost"
            size="sm"
            aria-label={t('close')}
            icon={<CloseIcon size={12} />}
            onClick={close}
          />
        </header>

        <div className="kb-toolbar">
          <label className="kb-toolbar__toggle">
            <span>{t('kbEnableLocal')}</span>
            <Switch
              checked={!disableLocal}
              label={t('kbEnableLocal')}
              onChange={(enabled) =>
                void rpc('settings.desktop_patch', { disable_local_hotkeys: !enabled }).catch(
                  () => {},
                )
              }
            />
          </label>
          {hasCustom && (
            <button type="button" className="kb-card__link" onClick={() => patchLocal({})}>
              {t('kbResetLocal')}
            </button>
          )}
        </div>

        <div className="kb-body">
          {!hasAny ? (
            <div className="kb-empty">
              <SearchIcon size={22} />
              <span>{t('kbEmpty')}</span>
            </div>
          ) : (
            <div className={singleCol ? 'kb-grid kb-grid--single' : 'kb-grid'}>
              {hasLeft && (
                <div className="kb-col">
                  {playback.length > 0 && (
                    <ShortcutCard
                      title={t('kbGroupPlayback')}
                      icon={<PlayIcon size={12} />}
                      accent
                      count={playback.length}
                    >
                      {renderLocalRows(playback)}
                    </ShortcutCard>
                  )}
                  {(navLocal.length > 0 || navFixed.length > 0) && (
                    <ShortcutCard
                      title={t('kbGroupNavigation')}
                      icon={<CompassIcon size={13} />}
                      count={navLocal.length + navFixed.length}
                    >
                      {renderLocalRows(navLocal)}
                      {navFixed.map((row) => (
                        <FixedRowView key={row.id} label={t(row.label)} combos={row.combos} />
                      ))}
                    </ShortcutCard>
                  )}
                </div>
              )}
              {hasRight && (
                <div className="kb-col">
                  <ShortcutCard
                    title={t('kbGroupPanels')}
                    icon={<LayoutGridIcon size={13} />}
                    count={panelsLocal.length + panelsFixed.length}
                  >
                    {renderLocalRows(panelsLocal)}
                    {panelsFixed.map((row) => (
                      <FixedRowView key={row.id} label={t(row.label)} combos={row.combos} />
                    ))}
                  </ShortcutCard>
                </div>
              )}
              {globals.length > 0 && globalHotkeys && (
                <ShortcutCard
                  title={t('kbGroupGlobal')}
                  icon={<GlobeIcon size={13} />}
                  wide
                  count={globals.length}
                  action={
                    <button type="button" className="kb-card__link" onClick={openGlobalSettings}>
                      {t('kbConfigureGlobal')}
                    </button>
                  }
                >
                  {globals.map((item) => (
                    <div key={item.id} className="kb-row">
                      <span className="kb-row__label">{t(item.labelKey)}</span>
                      <span className="kb-row__keys">
                        <HotkeyCaps value={globalHotkeys[item.id]} />
                      </span>
                    </div>
                  ))}
                </ShortcutCard>
              )}
            </div>
          )}
        </div>

        <footer className="kb-foot">
          <span className="kb-foot__hint">
            <kbd data-ui="kbd" className="kb-cap">
              Esc
            </kbd>
            <span>{t('kbCloseOverlay')}</span>
          </span>
          <div className="kb-foot__acts">
            {globals.length === 0 && (
              <Button variant="ghost" size="sm" onClick={openGlobalSettings}>
                {t('kbGroupGlobal')}
              </Button>
            )}
            <Button variant="ghost" size="md" onClick={close}>
              {t('close')}
            </Button>
          </div>
        </footer>
      </div>
    </Modal>
  );
});
