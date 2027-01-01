import { memo } from 'react';
import { rpc, useMobileUi } from '../core';
import type { ChatConv } from '../core/gen/rpc';
import { useT } from '../i18n';
import { navigate } from '../router';
import {
  ArchiveIcon,
  BanIcon,
  BellIcon,
  BellOffIcon,
  CheckCheckIcon,
  FullscreenIcon,
  Menu,
  MenuItem,
  MenuSeparator,
  MiniPlayerIcon,
  PinIcon,
  TrashIcon,
  UserIcon,
} from '../ui';
import { openUserProfile, STAR_CHAT_ID } from './format';
import { chatPath, useMoveToDock } from './openChat';

export type RowMenuState = {
  conv: ChatConv;
  x: number;
  y: number;
};

export const RowContextMenu = memo(function RowContextMenu({
  state,
  variant,
  onClose,
}: {
  state: RowMenuState | null;
  variant: 'page' | 'dock';
  onClose: () => void;
}) {
  const t = useT();
  const mobile = useMobileUi();
  const moveToDock = useMoveToDock();
  if (!state) return null;
  const c = state.conv;
  const isStar = c.id === STAR_CHAT_ID;

  const patch = (me: {
    mute?: { kind: 'off' } | { kind: 'forever' } | null;
    notify?: 'all' | 'mentions' | 'none' | null;
    pinned?: boolean | null;
    archived?: boolean | null;
  }) => {
    void rpc('chat.update', {
      conv: c.id,
      patch: {
        meta: null,
        avatar: null,
        me: {
          mute: me.mute ?? null,
          notify: me.notify ?? null,
          pinned: me.pinned ?? null,
          archived: me.archived ?? null,
        },
      },
    }).catch(() => {});
  };

  return (
    <Menu
      open
      point={{ x: state.x, y: state.y }}
      width={210}
      ariaLabel={t('chMenuMore')}
      onClose={onClose}
    >
      {variant === 'page' ? (
        !mobile && (
          <MenuItem
            icon={<MiniPlayerIcon size={14} />}
            label={t('chMenuOpenDock')}
            onClick={() => {
              onClose();
              moveToDock(c.id);
            }}
          />
        )
      ) : (
        <MenuItem
          icon={<FullscreenIcon size={14} />}
          label={t('chMenuOpenPage')}
          onClick={() => {
            onClose();
            navigate(chatPath(c.id));
          }}
        />
      )}
      {!isStar && (
        <MenuItem
          icon={<PinIcon size={14} />}
          label={t(c.pinned ? 'chMenuUnpin' : 'chMenuPin')}
          onClick={() => {
            onClose();
            patch({ pinned: !c.pinned });
          }}
        />
      )}
      {c.unread > 0 && (
        <MenuItem
          icon={<CheckCheckIcon size={14} />}
          label={t('chMenuRead')}
          onClick={() => {
            onClose();
            void rpc('ui.chat_mark_read', { conv: c.id }).catch(() => {});
          }}
        />
      )}
      <MenuSeparator />
      {c.muted ? (
        <MenuItem
          icon={<BellIcon size={14} />}
          label={t('chMenuUnmute')}
          onClick={() => {
            onClose();
            patch({ mute: { kind: 'off' }, notify: 'all' });
          }}
        />
      ) : (
        <>
          <MenuItem
            icon={<BellOffIcon size={14} />}
            label={t('chMenuMute1h')}
            onClick={() => {
              onClose();
              void rpc('ui.chat_mute_hours', { conv: c.id, hours: 1 }).catch(() => {});
            }}
          />
          <MenuItem
            icon={<BellOffIcon size={14} />}
            label={t('chMenuMute8h')}
            onClick={() => {
              onClose();
              void rpc('ui.chat_mute_hours', { conv: c.id, hours: 8 }).catch(() => {});
            }}
          />
          <MenuItem
            icon={<BellOffIcon size={14} />}
            label={t('chMenuMuteForever')}
            onClick={() => {
              onClose();
              patch({ mute: { kind: 'forever' } });
            }}
          />
        </>
      )}
      {!isStar && (
        <MenuItem
          icon={<ArchiveIcon size={14} />}
          label={t(c.archived ? 'chMenuUnarchive' : 'chMenuArchive')}
          onClick={() => {
            onClose();
            patch({ archived: !c.archived });
          }}
        />
      )}
      {!isStar && <MenuSeparator />}
      {c.kind === 'direct' && c.peer && (
        <>
          <MenuItem
            icon={<UserIcon size={14} />}
            label={t('chProfile')}
            onClick={() => {
              onClose();
              openUserProfile(c.peer!);
            }}
          />
          <MenuItem
            icon={<BanIcon size={14} />}
            label={t('chMenuBlock')}
            onClick={() => {
              onClose();
              void rpc('chat.block', { user_id: c.peer! }).catch(() => {});
            }}
          />
        </>
      )}
      {!isStar && (
        <MenuItem
          icon={<TrashIcon size={14} />}
          label={t('chMenuDelete')}
          danger
          onClick={() => {
            onClose();
            void rpc('ui.chat_open_delete', { conv: c.id }).catch(() => {});
          }}
        />
      )}
    </Menu>
  );
});
