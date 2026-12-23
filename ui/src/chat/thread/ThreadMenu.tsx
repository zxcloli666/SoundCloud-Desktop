import { memo, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import {
  BanIcon,
  BellOffIcon,
  CloseIcon,
  EllipsisIcon,
  EyeIcon,
  EyeOffIcon,
  FlagIcon,
  ImageIcon,
  MenuSeparator,
  TimerIcon,
  TrashIcon,
} from '../../ui';
import { convTitle, STAR_CHAT_ID } from '../format';
import { InfoIcon, ScrollTextIcon } from '../threadIcons';

export const ThreadMenu = memo(function ThreadMenu({
  convId,
  hasTimer,
  isPublicStaff,
}: {
  convId: string;
  hasTimer: boolean;
  isPublicStaff: boolean;
}) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const wrapRef = useRef<HTMLDivElement | null>(null);
  const conv = useSlice(`chat_conv:${convId}`, (c) => (open ? c : undefined));
  const bgMenu = useSlice(`ui_chat_backdrop:${convId}`, (b) => (open ? b?.menu : undefined));
  const infoOpen = useSlice('ui.chat_thread_modals', (m) => m?.info?.conv_id === convId);

  useEffect(() => {
    if (!open) return;
    const onDown = (e: PointerEvent) => {
      if (e.target instanceof Node && wrapRef.current?.contains(e.target)) return;
      setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        e.stopPropagation();
        setOpen(false);
      }
    };
    window.addEventListener('pointerdown', onDown, true);
    window.addEventListener('keydown', onKey, true);
    return () => {
      window.removeEventListener('pointerdown', onDown, true);
      window.removeEventListener('keydown', onKey, true);
    };
  }, [open]);

  const title = convTitle(conv, t);
  const isDirect = conv?.kind === 'direct';
  const isPublic = conv?.kind === 'public';
  const isStar = convId === STAR_CHAT_ID;

  const run = (fn: () => void) => {
    setOpen(false);
    fn();
  };

  return (
    <div ref={wrapRef} className="ch-th-menu-wrap">
      <button
        type="button"
        title={t('chThMenuMore')}
        aria-label={t('chThMenuMore')}
        aria-expanded={open}
        onClick={() => setOpen((v) => !v)}
        className="ch-icon-round"
      >
        <EllipsisIcon size={16} />
      </button>
      {open && conv && (
        <div role="menu" data-ui="chat-thread-menu" className="ui-menu ch-th-menu">
          <button
            type="button"
            role="menuitem"
            className="ui-menu__item"
            onClick={() =>
              run(() => {
                if (infoOpen) {
                  void rpc('ui.chat_info_close');
                } else {
                  void rpc('ui.chat_info_open', { conv: convId, tab: null });
                }
              })
            }
          >
            <span className="ui-menu__icon">
              <InfoIcon size={14} />
            </span>
            <span className="ui-menu__label">{t('chThMenuInfo')}</span>
          </button>
          {conv.kind !== 'self' && (
            <button
              type="button"
              role="menuitem"
              className="ui-menu__item"
              onClick={() => run(() => void rpc('ui.chat_thread_toggle_mute', { conv: convId }))}
            >
              <span className="ui-menu__icon">
                <BellOffIcon size={14} />
              </span>
              <span className="ui-menu__label">
                {conv.muted ? t('chThMenuUnmute') : t('chThMenuMute')}
              </span>
            </button>
          )}
          {hasTimer && (
            <button
              type="button"
              role="menuitem"
              className="ui-menu__item"
              onClick={() =>
                run(() => void rpc('ui.chat_info_open', { conv: convId, tab: 'tracks' }))
              }
            >
              <span className="ui-menu__icon">
                <TimerIcon size={14} />
              </span>
              <span className="ui-menu__label">{t('chThTimerTitle')}</span>
            </button>
          )}
          {isPublic && isPublicStaff && (
            <button
              type="button"
              role="menuitem"
              className="ui-menu__item"
              onClick={() => run(() => void rpc('ui.chat_info_open', { conv: convId, tab: 'log' }))}
            >
              <span className="ui-menu__icon">
                <ScrollTextIcon size={14} />
              </span>
              <span className="ui-menu__label">{t('chPubMenuLog')}</span>
            </button>
          )}
          {bgMenu?.can_edit && (
            <button
              type="button"
              role="menuitem"
              className="ui-menu__item"
              onClick={() =>
                run(() => void rpc('ui.chat_backdrop_open', { kind: 'picker', scope: convId }))
              }
            >
              <span className="ui-menu__icon">
                <ImageIcon size={14} />
              </span>
              <span className="ui-menu__label">{t('chBgTitle')}</span>
            </button>
          )}
          {bgMenu?.can_toggle_hide && (
            <button
              type="button"
              role="menuitem"
              className="ui-menu__item"
              onClick={() =>
                run(
                  () => void rpc('ui.chat_backdrop_hide', { conv: convId, hidden: !bgMenu.hidden }),
                )
              }
            >
              <span className="ui-menu__icon">
                {bgMenu.hidden ? <EyeIcon size={14} /> : <EyeOffIcon size={14} />}
              </span>
              <span className="ui-menu__label">{t(bgMenu.hidden ? 'chBgShow' : 'chBgHide')}</span>
            </button>
          )}
          {bgMenu?.can_report && (
            <button
              type="button"
              role="menuitem"
              className="ui-menu__item"
              onClick={() =>
                run(() => void rpc('ui.chat_backdrop_open', { kind: 'report', scope: convId }))
              }
            >
              <span className="ui-menu__icon">
                <FlagIcon size={14} />
              </span>
              <span className="ui-menu__label">{t('chBgReportEntry')}</span>
            </button>
          )}
          {bgMenu?.can_clear && (
            <button
              type="button"
              role="menuitem"
              className="ui-menu__item"
              onClick={() => run(() => void rpc('ui.chat_backdrop_clear', { conv: convId }))}
            >
              <span className="ui-menu__icon">
                <CloseIcon size={14} />
              </span>
              <span className="ui-menu__label">{t('chBgClear')}</span>
            </button>
          )}
          {(isDirect || (conv.kind === 'group' && !isStar)) && <MenuSeparator />}
          {isDirect && conv.peer && (
            <>
              <button
                type="button"
                role="menuitem"
                className="ui-menu__item is-danger"
                onClick={() => run(() => void rpc('chat.block', { user_id: conv.peer! }))}
              >
                <span className="ui-menu__icon">
                  <BanIcon size={14} />
                </span>
                <span className="ui-menu__label">{t('chMenuBlock')}</span>
              </button>
              <button
                type="button"
                role="menuitem"
                className="ui-menu__item is-danger"
                onClick={() =>
                  run(
                    () =>
                      void rpc('ui.chat_open_report', {
                        conv: convId,
                        user_id: conv.peer!,
                        name: title,
                        seq_from: 0,
                        seq_to: 0,
                      }),
                  )
                }
              >
                <span className="ui-menu__icon">
                  <FlagIcon size={14} />
                </span>
                <span className="ui-menu__label">{t('chThActReport')}</span>
              </button>
            </>
          )}
          {!isPublic && !isStar && conv.kind !== 'self' && conv.kind !== 'room' && (
            <button
              type="button"
              role="menuitem"
              className="ui-menu__item is-danger"
              onClick={() => run(() => void rpc('ui.chat_open_delete', { conv: convId }))}
            >
              <span className="ui-menu__icon">
                <TrashIcon size={14} />
              </span>
              <span className="ui-menu__label">{t('chMenuDelete')}</span>
            </button>
          )}
        </div>
      )}
    </div>
  );
});
