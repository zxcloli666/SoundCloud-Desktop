import { Fragment, memo, type ReactNode, useMemo, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { HotkeyAction } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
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
} from '../ui';
import './KeybindingsModal.css';

const IS_MAC = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform);
const MOD = IS_MAC ? '⌘' : 'Ctrl';
const ALT = IS_MAC ? '⌥' : 'Alt';

type ShortcutRow = {
  id: string;
  label: MessageKey;
  combos: ReadonlyArray<ReadonlyArray<string>>;
};

const PLAYBACK_ROWS: ReadonlyArray<ShortcutRow> = [
  { id: 'play', label: 'kbPlayPause', combos: [['Space'], ['K']] },
  { id: 'back', label: 'kbSeekBack', combos: [['←']] },
  { id: 'fwd', label: 'kbSeekForward', combos: [['→']] },
  { id: 'prev', label: 'kbPrevTrack', combos: [['P']] },
  { id: 'next', label: 'kbNextTrack', combos: [['N']] },
  { id: 'shuffle', label: 'kbShuffle', combos: [['S']] },
  { id: 'repeat', label: 'kbRepeat', combos: [['R']] },
  { id: 'loop', label: 'kbAbLoop', combos: [['B']] },
  { id: 'volUp', label: 'kbVolumeUp', combos: [['↑']] },
  { id: 'volDown', label: 'kbVolumeDown', combos: [['↓']] },
  { id: 'mute', label: 'kbMute', combos: [['M']] },
];

const NAV_ROWS: ReadonlyArray<ShortcutRow> = [
  { id: 'search', label: 'kbSearch', combos: [[MOD, 'K'], ['/']] },
  { id: 'find', label: 'kbFindInPlaylist', combos: [[MOD, 'F']] },
];

const WINDOW_ROWS: ReadonlyArray<ShortcutRow> = [
  { id: 'queue', label: 'kbQueue', combos: [['Q']] },
  { id: 'lyrics', label: 'kbLyrics', combos: [['L']] },
  { id: 'lyPrev', label: 'kbLyricsEarlier', combos: [[',']] },
  { id: 'lyNext', label: 'kbLyricsLater', combos: [['.']] },
  { id: 'sidebar', label: 'kbSidebar', combos: [['[']] },
  { id: 'fullscreen', label: 'kbFullscreen', combos: [['F11']] },
  { id: 'zoomIn', label: 'kbZoomIn', combos: [[MOD, '+']] },
  { id: 'zoomOut', label: 'kbZoomOut', combos: [[MOD, '-']] },
  { id: 'zoomReset', label: 'kbZoomReset', combos: [[MOD, '0']] },
  { id: 'safeCss', label: 'kbSafeCss', combos: [[MOD, ALT, 'Shift', 'C']] },
  { id: 'shortcuts', label: 'kbShortcuts', combos: [[MOD, '/']] },
  { id: 'close', label: 'kbCloseOverlay', combos: [['Esc']] },
];

const GLOBAL_ACTIONS: ReadonlyArray<{ id: HotkeyAction; labelKey: MessageKey }> = [
  { id: 'play_pause', labelKey: 'stHkPlayPause' },
  { id: 'next', labelKey: 'stHkNext' },
  { id: 'prev', labelKey: 'stHkPrev' },
  { id: 'volume_up', labelKey: 'stHkVolUp' },
  { id: 'volume_down', labelKey: 'stHkVolDown' },
  { id: 'mute', labelKey: 'stHkMute' },
  { id: 'like', labelKey: 'stHkLike' },
  { id: 'seek_forward', labelKey: 'stHkSeekFwd' },
  { id: 'seek_back', labelKey: 'stHkSeekBack' },
  { id: 'mini_player_toggle', labelKey: 'stHkMiniToggle' },
  { id: 'mini_player_mode', labelKey: 'stHkMiniMode' },
  { id: 'mini_player_click_through', labelKey: 'stHkMiniClickThrough' },
];

function matchesRow(query: string, label: string, keysText: string): boolean {
  if (!query) return true;
  return label.toLowerCase().includes(query) || keysText.toLowerCase().includes(query);
}

const ShortcutCard = memo(function ShortcutCard({
  title,
  icon,
  accent = false,
  wide = false,
  action,
  count,
  children,
}: {
  title: string;
  icon: ReactNode;
  accent?: boolean;
  wide?: boolean;
  action?: ReactNode;
  count: number;
  children: ReactNode;
}) {
  return (
    <section className={wide ? 'kb-card kb-card--wide' : 'kb-card'}>
      <header className="kb-card__head">
        <div className="kb-card__lead">
          <span className={accent ? 'kb-card__icon kb-card__icon--accent' : 'kb-card__icon'}>
            {icon}
          </span>
          <h3 className="kb-card__title">{title}</h3>
          <span className="kb-card__count">{count}</span>
        </div>
        {action}
      </header>
      <div className={wide ? 'kb-list kb-list--cols' : 'kb-list'}>{children}</div>
    </section>
  );
});

const ShortcutRowView = memo(function ShortcutRowView({
  label,
  combos,
}: {
  label: string;
  combos: ReadonlyArray<ReadonlyArray<string>>;
}) {
  return (
    <div className="kb-row">
      <span className="kb-row__label">{label}</span>
      <span className="kb-row__keys">
        {combos.map((combo, cIdx) => (
          <Fragment key={combo.join('+')}>
            {cIdx > 0 && (
              <span className="kb-or" aria-hidden="true">
                /
              </span>
            )}
            <span className="kb-combo">
              {combo.map((key) => (
                <kbd key={key} data-ui="kbd" className="kb-cap">
                  {key}
                </kbd>
              ))}
            </span>
          </Fragment>
        ))}
      </span>
    </div>
  );
});

export const KeybindingsModal = memo(function KeybindingsModal() {
  const t = useT();
  const open = useSlice('ui.shell', (s) => s?.shortcuts_open ?? false);
  const globalEnabled = useSlice('settings.desktop', (s) => s?.global_hotkeys_enabled ?? false);
  const globalHotkeys = useSlice('settings.desktop', (s) => s?.global_hotkeys);
  const [query, setQuery] = useState('');

  const close = () => {
    setQuery('');
    void rpc('ui.set_shortcuts_open', { open: false }).catch(() => {});
  };

  const openGlobalSettings = () => {
    close();
    openSettings('general');
  };

  const q = query.trim().toLowerCase();

  const playback = useMemo(
    () =>
      PLAYBACK_ROWS.filter((r) =>
        matchesRow(q, t(r.label), r.combos.map((c) => c.join(' ')).join(' ')),
      ),
    [q, t],
  );

  const nav = useMemo(
    () =>
      NAV_ROWS.filter((r) => matchesRow(q, t(r.label), r.combos.map((c) => c.join(' ')).join(' '))),
    [q, t],
  );

  const win = useMemo(
    () =>
      WINDOW_ROWS.filter((r) =>
        matchesRow(q, t(r.label), r.combos.map((c) => c.join(' ')).join(' ')),
      ),
    [q, t],
  );

  const globals = useMemo(() => {
    if (!globalEnabled || !globalHotkeys) return [];
    return GLOBAL_ACTIONS.filter((item) => {
      const value = globalHotkeys[item.id];
      if (!value) return false;
      return matchesRow(q, t(item.labelKey), value);
    });
  }, [globalEnabled, globalHotkeys, q, t]);

  const hasLeft = playback.length > 0 || nav.length > 0;
  const hasRight = win.length > 0;
  const hasAny = hasLeft || hasRight || globals.length > 0;
  const singleCol = (hasLeft ? 1 : 0) + (hasRight ? 1 : 0) === 1;

  return (
    <Modal open={open} bare width={780} closeLabel={t('close')} onClose={close}>
      <div className="kb-modal">
        <header className="kb-head">
          <div className="kb-head__lead">
            <span className="kb-head__badge" aria-hidden="true">
              <KeyboardIcon size={18} />
            </span>
            <div className="kb-head__titles">
              <h2 className="kb-head__title">{t('kbTitle')}</h2>
              <p className="kb-head__sub">{t('kbHint')}</p>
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
                      {playback.map((row) => (
                        <ShortcutRowView key={row.id} label={t(row.label)} combos={row.combos} />
                      ))}
                    </ShortcutCard>
                  )}
                  {nav.length > 0 && (
                    <ShortcutCard
                      title={t('kbGroupNavigation')}
                      icon={<CompassIcon size={13} />}
                      count={nav.length}
                    >
                      {nav.map((row) => (
                        <ShortcutRowView key={row.id} label={t(row.label)} combos={row.combos} />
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
                    count={win.length}
                  >
                    {win.map((row) => (
                      <ShortcutRowView key={row.id} label={t(row.label)} combos={row.combos} />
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
