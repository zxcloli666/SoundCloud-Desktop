import { memo, useEffect } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../core';
import type { ShellToast } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import {
  Button,
  CloseIcon,
  Empty,
  IconButton,
  Modal,
  MusicNoteIcon,
  QueueIcon,
  resolveTrackDisplay,
  WaveIcon,
} from '../ui';
import './ShellHosts.css';

const IS_MAC = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform);

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

export const ThemeTryBar = memo(function ThemeTryBar() {
  const t = useT();
  const trial = useSlice('themes.trial', (s) => s?.active ?? null);
  if (!trial) return null;

  return createPortal(
    <div className="sh-try-wrap">
      <div className="sh-try-bar">
        <span className="sh-try-bar__time">{trial.remainingSecs}s</span>
        <span className="sh-try-bar__name">{trial.name}</span>
        <Button
          variant="ghost"
          size="sm"
          onClick={() => void rpc('themes.try_revert').catch(() => {})}
        >
          {t('themeRevert')}
        </Button>
        <Button
          variant="primary"
          size="sm"
          onClick={() => void rpc('themes.try_keep').catch(() => {})}
        >
          {t('themeKeep')}
        </Button>
      </div>
    </div>,
    portalRoot(),
  );
});

const TOAST_KEY_MAP: Record<string, MessageKey> = {
  'themes.safe_mode_off': 'toastSafeModeOff',
  'themes.safe_mode_on': 'toastSafeModeOn',
};

function toastLabel(toast: ShellToast, t: (key: MessageKey) => string): string {
  if (toast.text) return toast.text;
  const mapped = TOAST_KEY_MAP[toast.key];
  return mapped ? t(mapped) : t('toastNoticeFallback');
}

export const ToastHost = memo(function ToastHost() {
  const t = useT();
  const toasts = useSlice('ui.toasts', (list) => list ?? []);
  if (toasts.length === 0) return null;

  return createPortal(
    <div className="sh-toasts" aria-live="polite">
      {toasts.map((toast) => (
        <div
          key={toast.id}
          data-ui="toast"
          data-sonner-toast=""
          data-tone={toast.tone}
          className="sh-toast"
        >
          <span className="sh-toast__dot" aria-hidden="true" />
          <span className="sh-toast__msg">{toastLabel(toast, t)}</span>
          {toast.actionRoute && toast.actionKey && (
            <Button
              variant="ghost"
              size="xs"
              pill
              onClick={() => {
                if (toast.actionRoute) navigate(toast.actionRoute);
                void rpc('ui.dismiss_toast', { id: toast.id }).catch(() => {});
              }}
            >
              {toast.actionKey === 'settings' ? t('navSettings') : t('open')}
            </Button>
          )}
          <IconButton
            variant="ghost"
            size="xs"
            aria-label={t('close')}
            icon={<CloseIcon size={10} />}
            onClick={() => void rpc('ui.dismiss_toast', { id: toast.id }).catch(() => {})}
          />
        </div>
      ))}
    </div>,
    portalRoot(),
  );
});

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
    rows: [{ label: 'kbSearch', keys: [IS_MAC ? '⌘' : 'Ctrl', 'K'] }],
  },
  {
    group: 'kbGroupPanels',
    rows: [
      { label: 'kbQueue', keys: ['Q'] },
      { label: 'kbLyrics', keys: ['L'] },
      { label: 'kbSidebar', keys: ['['] },
      { label: 'kbFullscreen', keys: ['F11'] },
      { label: 'kbSafeCss', keys: [IS_MAC ? '⌘' : 'Ctrl', IS_MAC ? '⌥' : 'Alt', 'Shift', 'C'] },
      { label: 'kbShortcuts', keys: [IS_MAC ? '⌘' : 'Ctrl', '/'] },
    ],
  },
];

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
              <div key={row.label} className="sh-kb-row">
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
      </div>
    </Modal>
  );
});

const QueueTrackRow = memo(function QueueTrackRow({
  urn,
  index,
  tone,
}: {
  urn: string;
  index: number;
  tone: 'played' | 'now' | 'next';
}) {
  const t = useT();
  const track = useSlice(`track:${urn}`, (v) => v);
  const local = useSlice(`local_track:${urn}`, (v) => v);
  const info = resolveTrackDisplay(track, local, urn);

  return (
    <button
      type="button"
      data-ui="queue-item"
      data-tone={tone}
      className="sh-q-item"
      onClick={() => void rpc('player.play_index', { index }).catch(() => {})}
    >
      <span className="sh-q-item__art">
        {info.cover ? (
          <img src={info.cover} alt="" decoding="async" />
        ) : (
          <MusicNoteIcon size={14} />
        )}
      </span>
      <span className="sh-q-item__copy">
        <span className="sh-q-item__title">{info.title}</span>
        {info.artist && <span className="sh-q-item__artist">{info.artist}</span>}
      </span>
      {tone === 'now' && <span className="sh-q-item__now">{t('play')}</span>}
    </button>
  );
});

export const QueueDrawer = memo(function QueueDrawer() {
  const t = useT();
  const open = useSlice('ui.shell', (s) => s?.queueOpen ?? false);
  const tracks = useSlice('player.queue', (q) => q?.tracks ?? []);
  const currentIdx = useSlice('player.queue', (q) => q?.index ?? -1);

  useEffect(() => {
    document.documentElement.style.setProperty('--right-dock', open ? '332px' : '0px');
    return () => {
      document.documentElement.style.setProperty('--right-dock', '0px');
    };
  }, [open]);

  if (!open) return null;

  return (
    <aside data-ui="queue" data-state="open" className="sh-queue">
      <div className="sh-queue__head">
        <span className="sh-queue__title">
          <QueueIcon size={15} />
          <span>{t('queue')}</span>
          {tracks.length > 0 && <span className="sh-queue__count">{tracks.length}</span>}
        </span>
        <div className="sh-queue__acts">
          {tracks.length > 0 && (
            <Button
              variant="ghost"
              size="xs"
              data-ui="queue-clear"
              onClick={() => void rpc('player.queue_clear').catch(() => {})}
            >
              {t('clear')}
            </Button>
          )}
          <IconButton
            variant="ghost"
            size="sm"
            data-ui="queue-close"
            aria-label={t('close')}
            icon={<CloseIcon size={11} />}
            onClick={() => void rpc('ui.set_queue_open', { open: false }).catch(() => {})}
          />
        </div>
      </div>
      <div className="sh-queue__body">
        {tracks.length === 0 ? (
          <Empty
            compact
            dataUi="queue-empty"
            icon={<QueueIcon size={20} />}
            title={t('queueEmpty')}
            hint={t('queueEmptyHint')}
            actionLabel={t('playWave')}
            actionIcon={<WaveIcon size={13} />}
            onAction={() => void rpc('library.play_station', { station: 'wave' }).catch(() => {})}
          />
        ) : (
          tracks
            .slice(0, 60)
            .map((urn, idx) => (
              <QueueTrackRow
                key={`${urn}:${idx}`}
                urn={urn}
                index={idx}
                tone={idx < currentIdx ? 'played' : idx === currentIdx ? 'now' : 'next'}
              />
            ))
        )}
      </div>
    </aside>
  );
});
