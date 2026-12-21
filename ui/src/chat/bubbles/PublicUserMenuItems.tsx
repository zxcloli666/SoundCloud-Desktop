import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useLang, useT } from '../../i18n';
import { BanIcon, MenuSeparator } from '../../ui';
import { formatDurationLabel } from '../threadFormat';
import { GavelIcon, ShieldCheckIcon, ShieldOffIcon, VolumeMuteIcon } from '../threadIcons';

const EMPTY_NUMS: readonly number[] = [];

export const PublicUserMenuItems = memo(function PublicUserMenuItems({
  convId,
  userId,
  authorName,
  avatar,
  onRun,
}: {
  convId: string;
  userId: string;
  authorName: string;
  avatar: string | null;
  onRun: (fn: () => void) => void;
}) {
  const t = useT();
  const lang = useLang();
  const publicState = useSlice('chat.public', (p) => p);
  const members = useSlice(`chat_members:${convId}`, (m) => m);
  const muteOptions = useSlice(
    'ui.chat_thread_modals',
    (m) => m?.public_mute_options ?? EMPTY_NUMS,
  );
  const sanction = publicState?.sanctions[userId];
  const isOwner = publicState?.role === 'owner';
  const targetIsMod = members?.list.find((m) => m.user_id === userId)?.role === 'admin';

  return (
    <>
      <MenuSeparator />
      {sanction?.muted_until ? (
        <button
          type="button"
          role="menuitem"
          className="ui-menu__item"
          onClick={() =>
            onRun(
              () =>
                void rpc('ui.chat_public_quick_moderate', {
                  user_id: userId,
                  name: authorName,
                  action: { kind: 'unmute' },
                }),
            )
          }
        >
          <span className="ui-menu__icon">
            <VolumeMuteIcon size={14} />
          </span>
          <span className="ui-menu__label">{t('chPubMenuUnmute')}</span>
        </button>
      ) : (
        muteOptions.map((sec) => (
          <button
            key={sec}
            type="button"
            role="menuitem"
            className="ui-menu__item"
            onClick={() =>
              onRun(
                () =>
                  void rpc('ui.chat_public_sanction_open', {
                    conv: convId,
                    user_id: userId,
                    name: authorName,
                    avatar,
                    kind: 'mute',
                    seconds: sec,
                  }),
              )
            }
          >
            <span className="ui-menu__icon">
              <VolumeMuteIcon size={14} />
            </span>
            <span className="ui-menu__label">
              {t('chPubMenuMute', { duration: formatDurationLabel(sec, t, lang) })}
            </span>
          </button>
        ))
      )}
      {sanction?.banned ? (
        <button
          type="button"
          role="menuitem"
          className="ui-menu__item"
          onClick={() =>
            onRun(
              () =>
                void rpc('ui.chat_public_quick_moderate', {
                  user_id: userId,
                  name: authorName,
                  action: { kind: 'unban' },
                }),
            )
          }
        >
          <span className="ui-menu__icon">
            <GavelIcon size={14} />
          </span>
          <span className="ui-menu__label">{t('chPubMenuUnban')}</span>
        </button>
      ) : (
        <button
          type="button"
          role="menuitem"
          className="ui-menu__item is-danger"
          onClick={() =>
            onRun(
              () =>
                void rpc('ui.chat_public_sanction_open', {
                  conv: convId,
                  user_id: userId,
                  name: authorName,
                  avatar,
                  kind: 'ban',
                  seconds: null,
                }),
            )
          }
        >
          <span className="ui-menu__icon">
            <BanIcon size={14} />
          </span>
          <span className="ui-menu__label">{t('chPubMenuBan')}</span>
        </button>
      )}
      {isOwner && (
        <button
          type="button"
          role="menuitem"
          className="ui-menu__item"
          onClick={() =>
            onRun(
              () =>
                void rpc('ui.chat_public_quick_moderate', {
                  user_id: userId,
                  name: authorName,
                  action: { kind: 'moderator', on: !targetIsMod },
                }),
            )
          }
        >
          <span className="ui-menu__icon">
            {targetIsMod ? <ShieldOffIcon size={14} /> : <ShieldCheckIcon size={14} />}
          </span>
          <span className="ui-menu__label">
            {targetIsMod ? t('chPubMenuDropMod') : t('chPubMenuMakeMod')}
          </span>
        </button>
      )}
    </>
  );
});
