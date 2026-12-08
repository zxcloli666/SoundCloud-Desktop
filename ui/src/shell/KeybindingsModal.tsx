import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { HotkeyAction } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { Button, HotkeyCaps, Modal } from '../ui';

const IS_MAC = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform);
const MOD = IS_MAC ? '⌘' : 'Ctrl';

const SHORTCUTS: ReadonlyArray<{
  group: MessageKey;
  rows: ReadonlyArray<{ label: MessageKey; keys: string[] }>;
}> = [
  {
    group: 'kbGroupPlayback',
    rows: [
      { label: 'kbPlayPause', keys: ['Space', 'K'] },
      { label: 'kbSeekBack', keys: ['←'] },
      { label: 'kbSeekForward', keys: ['→'] },
      { label: 'kbPrevTrack', keys: ['P'] },
      { label: 'kbNextTrack', keys: ['N'] },
      { label: 'kbShuffle', keys: ['S'] },
      { label: 'kbRepeat', keys: ['R'] },
      { label: 'kbAbLoop', keys: ['B'] },
      { label: 'kbVolumeUp', keys: ['↑'] },
      { label: 'kbVolumeDown', keys: ['↓'] },
      { label: 'kbMute', keys: ['M'] },
    ],
  },
  {
    group: 'kbGroupNavigation',
    rows: [
      { label: 'kbSearch', keys: [MOD, 'K'] },
      { label: 'kbSearch', keys: ['/'] },
      { label: 'kbFindInPlaylist', keys: [MOD, 'F'] },
    ],
  },
  {
    group: 'kbGroupPanels',
    rows: [
      { label: 'kbQueue', keys: ['Q'] },
      { label: 'kbLyrics', keys: ['L'] },
      { label: 'kbLyricsEarlier', keys: [','] },
      { label: 'kbLyricsLater', keys: ['.'] },
      { label: 'kbSidebar', keys: ['['] },
      { label: 'kbFullscreen', keys: ['F11'] },
      { label: 'kbZoomIn', keys: [MOD, '+'] },
      { label: 'kbZoomOut', keys: [MOD, '-'] },
      { label: 'kbZoomReset', keys: [MOD, '0'] },
      { label: 'kbSafeCss', keys: [MOD, IS_MAC ? '⌥' : 'Alt', 'Shift', 'C'] },
      { label: 'kbShortcuts', keys: [MOD, '/'] },
      { label: 'kbCloseOverlay', keys: ['Esc'] },
    ],
  },
];

const GLOBAL_ACTIONS: ReadonlyArray<{ id: HotkeyAction; labelKey: MessageKey }> = [
  { id: 'playPause', labelKey: 'stHkPlayPause' },
  { id: 'next', labelKey: 'stHkNext' },
  { id: 'prev', labelKey: 'stHkPrev' },
  { id: 'volumeUp', labelKey: 'stHkVolUp' },
  { id: 'volumeDown', labelKey: 'stHkVolDown' },
  { id: 'mute', labelKey: 'stHkMute' },
  { id: 'like', labelKey: 'stHkLike' },
  { id: 'seekForward', labelKey: 'stHkSeekFwd' },
  { id: 'seekBack', labelKey: 'stHkSeekBack' },
  { id: 'miniPlayerToggle', labelKey: 'stHkMiniToggle' },
  { id: 'miniPlayerMode', labelKey: 'stHkMiniMode' },
  { id: 'miniPlayerClickThrough', labelKey: 'stHkMiniClickThrough' },
];

const GlobalBindingsGroup = memo(function GlobalBindingsGroup() {
  const t = useT();
  const enabled = useSlice('settings.desktop', (s) => s?.globalHotkeysEnabled ?? false);
  const hotkeys = useSlice('settings.desktop', (s) => s?.globalHotkeys);

  if (!enabled || !hotkeys) return null;
  const active = GLOBAL_ACTIONS.filter((item) => Boolean(hotkeys[item.id]));
  if (active.length === 0) return null;

  return (
    <div className="sh-kb-group">
      <h3 className="sh-kb-group__title">{t('kbGroupGlobal')}</h3>
      {active.map((item) => (
        <div key={item.id} className="sh-kb-row">
          <span className="sh-kb-row__label">{t(item.labelKey)}</span>
          <span className="sh-kb-row__keys">
            <HotkeyCaps value={hotkeys[item.id]} />
          </span>
        </div>
      ))}
    </div>
  );
});
export const KeybindingsModal = memo(function KeybindingsModal() {
  const t = useT();
  const open = useSlice('ui.shell', (s) => s?.shortcutsOpen ?? false);
  const close = () => void rpc('ui.set_shortcuts_open', { open: false }).catch(() => {});

  return (
    <Modal
      open={open}
      title={t('kbTitle')}
      subtitle={t('kbHint')}
      closeLabel={t('close')}
      onClose={close}
      footer={
        <Button variant="ghost" size="md" onClick={close}>
          {t('close')}
        </Button>
      }
    >
      <div className="sh-kb-groups">
        {SHORTCUTS.map((group) => (
          <div key={group.group} className="sh-kb-group">
            <h3 className="sh-kb-group__title">{t(group.group)}</h3>
            {group.rows.map((row) => (
              <div key={`${row.label}-${row.keys.join('+')}`} className="sh-kb-row">
                <span className="sh-kb-row__label">{t(row.label)}</span>
                <span className="sh-kb-row__keys">
                  {row.keys.map((key) => (
                    <kbd key={key} data-ui="kbd" className="sh-kb-cap">
                      {key}
                    </kbd>
                  ))}
                </span>
              </div>
            ))}
          </div>
        ))}
        <GlobalBindingsGroup />
      </div>
    </Modal>
  );
});
