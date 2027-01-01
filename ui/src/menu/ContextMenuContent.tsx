import { Fragment, memo, type ReactNode } from 'react';
import type { ContextMenuItem, ContextMenuView, MenuIcon } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  ArrowDownToLineIcon,
  ArrowUpToLineIcon,
  BanIcon,
  CopyIcon,
  copyCoverImage,
  DiscIcon,
  DislikeIcon,
  DownloadIcon,
  ExpandIcon,
  HardDriveIcon,
  HeartIcon,
  ImageIcon,
  imageProxyUrl,
  LinkIcon,
  ListChecksIcon,
  ListEndIcon,
  ListStartIcon,
  ListXIcon,
  MenuSeparator,
  MomentsIcon,
  MusicNoteIcon,
  openCoverLightbox,
  PinIcon,
  PlayIcon,
  PlaylistAddIcon,
  SafeImg,
  SendIcon,
  StarIcon,
  TrashIcon,
  UserIcon,
} from '../ui';
import { closeMenu, runItem } from './contextMenuActions';

function renderIcon(icon: MenuIcon, active: boolean): ReactNode {
  switch (icon) {
    case 'play':
      return <PlayIcon size={14} />;
    case 'list_start':
      return <ListStartIcon size={14} />;
    case 'list_end':
      return <ListEndIcon size={14} />;
    case 'list_x':
      return <ListXIcon size={14} />;
    case 'list_checks':
      return <ListChecksIcon size={14} />;
    case 'heart':
      return <HeartIcon size={14} filled={active} />;
    case 'star':
      return <StarIcon size={14} filled={active} />;
    case 'playlist_add':
      return <PlaylistAddIcon size={14} />;
    case 'hard_drive':
      return <HardDriveIcon size={14} />;
    case 'download':
      return <DownloadIcon size={14} />;
    case 'image':
      return <ImageIcon size={14} />;
    case 'arrow_up':
      return <ArrowUpToLineIcon size={14} />;
    case 'arrow_down':
      return <ArrowDownToLineIcon size={14} />;
    case 'trash':
      return <TrashIcon size={14} />;
    case 'moments':
      return <MomentsIcon size={14} />;
    case 'disc':
      return <DiscIcon size={14} />;
    case 'user':
      return <UserIcon size={14} />;
    case 'link':
      return <LinkIcon size={14} />;
    case 'copy':
      return <CopyIcon size={14} />;
    case 'dislike':
      return <DislikeIcon size={14} />;
    case 'ban':
      return <BanIcon size={14} />;
    case 'pin':
      return <PinIcon size={14} />;
    case 'send':
      return <SendIcon size={14} />;
  }
}

const ContextMenuRow = memo(function ContextMenuRow({ item }: { item: ContextMenuItem }) {
  const t = useT();
  const label = t(
    item.label_key as MessageKey,
    item.label_arg ? { name: item.label_arg } : undefined,
  );
  const cls = ['ui-menu__item', item.active && 'is-active', item.danger && 'is-danger']
    .filter(Boolean)
    .join(' ');

  return (
    <button
      type="button"
      role="menuitem"
      data-ui="menu-item"
      data-menu-id={item.id}
      data-active={item.active ? 'true' : undefined}
      disabled={item.disabled}
      className={cls}
      onClick={() => void runItem(item.id)}
    >
      <span className="ui-menu__icon">{renderIcon(item.icon, item.active)}</span>
      <span className="ui-menu__label">{label}</span>
    </button>
  );
});

export const ContextMenuContent = memo(function ContextMenuContent({
  menu,
}: {
  menu: ContextMenuView;
}) {
  const t = useT();
  const cover = imageProxyUrl(menu.header.cover_raw, 't200x200');
  const fullCover = imageProxyUrl(menu.header.cover_raw, 't500x500');
  return (
    <>
      <div className="tcm-head">
        <span className="tcm-head__art">
          <SafeImg src={cover} alt="" decoding="async" fallback={<MusicNoteIcon size={15} />} />
        </span>
        <span className="tcm-head__copy">
          <span className="tcm-head__title">{menu.header.title}</span>
          {menu.header.subtitle && <span className="tcm-head__sub">{menu.header.subtitle}</span>}
        </span>
      </div>
      <MenuSeparator />
      {menu.groups.map((group, idx) => (
        <Fragment key={group.id}>
          {idx > 0 && <MenuSeparator />}
          {group.items.map((item) => (
            <ContextMenuRow key={item.id} item={item} />
          ))}
        </Fragment>
      ))}
      {fullCover && (
        <>
          <MenuSeparator />
          <button
            type="button"
            role="menuitem"
            data-ui="menu-item"
            data-menu-id="cover-view-full"
            className="ui-menu__item"
            onClick={() => {
              closeMenu();
              openCoverLightbox({
                src: fullCover,
                title: menu.header.title,
                subtitle: menu.header.subtitle ?? undefined,
              });
            }}
          >
            <span className="ui-menu__icon">
              <ExpandIcon size={14} />
            </span>
            <span className="ui-menu__label">{t('coverViewFull')}</span>
          </button>
          <button
            type="button"
            role="menuitem"
            data-ui="menu-item"
            data-menu-id="cover-copy-image"
            className="ui-menu__item"
            onClick={() => {
              closeMenu();
              void copyCoverImage(fullCover);
            }}
          >
            <span className="ui-menu__icon">
              <CopyIcon size={14} />
            </span>
            <span className="ui-menu__label">{t('coverCopyImage')}</span>
          </button>
        </>
      )}
    </>
  );
});
