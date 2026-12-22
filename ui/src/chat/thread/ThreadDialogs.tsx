import { memo, useState } from 'react';
import { rpc } from '../../core';
import type {
  ChatAddMembersView,
  ChatDeleteMsgView,
  ChatForwardView,
  ChatLinkConfirmView,
  ChatSanctionView,
  ChatShareTargetView,
} from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import { Avatar, CheckIcon, Modal, OpenExternalIcon, SearchIcon } from '../../ui';
import { ConversationAvatar } from '../ConversationAvatar';
import { chatErrorKey } from '../format';

function targetTitle(target: ChatShareTargetView, t: ReturnType<typeof useT>): string {
  if (target.kind === 'self') return t('chShareSaved');
  if (target.kind === 'public') return t('chPubTitle');
  return target.title?.trim() || t('chShareUntitled');
}

export const DeleteMsgDialog = memo(function DeleteMsgDialog({
  view,
}: {
  view: ChatDeleteMsgView;
}) {
  const t = useT();
  const close = () => void rpc('ui.chat_msg_delete_close').catch(() => {});
  const confirm = (forAll: boolean) => {
    void rpc('ui.chat_msg_delete_confirm', { for_all: forAll }).catch(() => {});
  };

  return (
    <Modal open onClose={close} title={t('chThDelTitle')} closeLabel={t('chCancel')} width={400}>
      <div data-ui="chat-delete-msg-dialog" className="ch-modal-col">
        {view.error && <p className="ch-modal__err">{t(chatErrorKey(view.error))}</p>}
        <div className="ch-modal__acts ch-modal__acts--col">
          {view.can_delete_for_all && (
            <button
              type="button"
              disabled={view.busy}
              onClick={() => confirm(true)}
              className="ch-btn ch-btn--danger"
            >
              {t('chThDelEveryone')}
            </button>
          )}
          <button
            type="button"
            disabled={view.busy}
            onClick={() => confirm(false)}
            className="ch-btn ch-btn--ghost"
          >
            {t('chThDelMe')}
          </button>
          <button
            type="button"
            disabled={view.busy}
            onClick={close}
            className="ch-btn ch-btn--ghost"
          >
            {t('chThCancel')}
          </button>
        </div>
      </div>
    </Modal>
  );
});

export const ForwardDialog = memo(function ForwardDialog({ view }: { view: ChatForwardView }) {
  const t = useT();
  const close = () => void rpc('ui.chat_msg_forward_close').catch(() => {});
  const count = view.selected.length;

  return (
    <Modal open onClose={close} title={t('chThActForward')} closeLabel={t('chCancel')} width={440}>
      <div data-ui="chat-forward-dialog" className="ch-share">
        <label className="ch-share__search">
          <SearchIcon size={14} />
          <input
            type="text"
            value={view.query}
            onChange={(e) =>
              void rpc('ui.chat_msg_forward_query', { query: e.target.value }).catch(() => {})
            }
            placeholder={t('chShareSearch')}
            className="ch-share__search-in"
          />
        </label>
        <div className="ch-fwd-list">
          {view.targets.map((target) => {
            const picked = view.selected.includes(target.id);
            const label = targetTitle(target, t);
            return (
              <button
                key={target.id}
                type="button"
                disabled={view.busy}
                onClick={() =>
                  void rpc('ui.chat_msg_forward_toggle', { conv: target.id }).catch(() => {})
                }
                className={picked ? 'ch-fwd-row is-picked' : 'ch-fwd-row'}
              >
                <ConversationAvatar
                  id={target.id}
                  kind={target.kind}
                  src={target.avatar}
                  name={label}
                  size={34}
                />
                <span className="ch-fwd-row__name">{label}</span>
                {picked && (
                  <span className="ch-fwd-row__check">
                    <CheckIcon size={13} />
                  </span>
                )}
              </button>
            );
          })}
          {view.targets.length === 0 && (
            <div className="ch-share__empty">{t('chShareNoMatch')}</div>
          )}
        </div>
        {view.error && <p className="ch-modal__err">{t(chatErrorKey(view.error))}</p>}
        <div className="ch-modal__acts">
          <button
            type="button"
            disabled={view.busy}
            onClick={close}
            className="ch-btn ch-btn--ghost"
          >
            {t('chThCancel')}
          </button>
          <button
            type="button"
            disabled={view.busy || count === 0}
            onClick={() => void rpc('ui.chat_msg_forward_send').catch(() => {})}
            className="ch-btn ch-btn--accent"
          >
            {count > 0 ? t('chShareSendCount', { count }) : t('chShareSend')}
          </button>
        </div>
      </div>
    </Modal>
  );
});

export const LinkConfirmDialog = memo(function LinkConfirmDialog({
  view,
}: {
  view: ChatLinkConfirmView;
}) {
  const t = useT();
  const close = () => void rpc('ui.chat_link_close').catch(() => {});
  return (
    <Modal open onClose={close} title={t('chThLinkTitle')} closeLabel={t('chCancel')} width={420}>
      <div data-ui="chat-link-dialog" className="ch-modal-col">
        <div className="ch-link-box">
          <span className="ch-link-box__host">{view.host}</span>
          <span className="ch-link-box__url">{view.url}</span>
        </div>
        <div className="ch-modal__acts">
          <button type="button" onClick={close} className="ch-btn ch-btn--ghost">
            {t('chThCancel')}
          </button>
          <button
            type="button"
            onClick={() => void rpc('ui.chat_link_confirm').catch(() => {})}
            className="ch-btn ch-btn--accent"
          >
            <OpenExternalIcon size={13} />
            <span>{t('chThLinkOpen')}</span>
          </button>
        </div>
      </div>
    </Modal>
  );
});

export const SanctionDialog = memo(function SanctionDialog({ view }: { view: ChatSanctionView }) {
  const t = useT();
  const reasonKey = `${view.user_id}:${view.kind}`;
  const [reasonState, setReasonState] = useState({ key: '', text: '' });
  const reason = reasonState.key === reasonKey ? reasonState.text : '';

  const close = () => void rpc('ui.chat_public_sanction_close').catch(() => {});
  const submit = () => {
    void rpc('ui.chat_public_sanction_submit', { reason: reason.trim() || null }).catch(() => {});
  };
  const title =
    view.kind === 'ban'
      ? t('chPubDlgBanTitle', { name: view.name })
      : t('chPubDlgMuteTitle', { name: view.name });

  return (
    <Modal open onClose={close} title={title} closeLabel={t('chCancel')} width={420}>
      <div data-ui="chat-sanction-dialog" className="ch-modal-col">
        <input
          type="text"
          value={reason}
          disabled={view.busy}
          onChange={(e) => setReasonState({ key: reasonKey, text: e.target.value })}
          placeholder={t('chPubDlgReason')}
          className="ch-share__comment"
        />
        {view.error && <p className="ch-modal__err">{t(chatErrorKey(view.error))}</p>}
        <div className="ch-modal__acts">
          <button
            type="button"
            disabled={view.busy}
            onClick={close}
            className="ch-btn ch-btn--ghost"
          >
            {t('chThCancel')}
          </button>
          <button
            type="button"
            disabled={view.busy}
            onClick={submit}
            className={view.kind === 'ban' ? 'ch-btn ch-btn--danger' : 'ch-btn ch-btn--accent'}
          >
            {view.kind === 'ban' ? t('chPubDlgBan') : t('chPubDlgMute')}
          </button>
        </div>
      </div>
    </Modal>
  );
});

export const AddMembersDialog = memo(function AddMembersDialog({
  view,
}: {
  view: ChatAddMembersView;
}) {
  const t = useT();
  const close = () => void rpc('ui.chat_add_members_close').catch(() => {});
  const title = view.mode === 'moderator' ? t('chPubStaffAdd') : t('chThInfoAddMembers');
  const count = view.picked.length;

  return (
    <Modal open onClose={close} title={title} closeLabel={t('chCancel')} width={420}>
      <div data-ui="chat-add-members-dialog" className="ch-share">
        <label className="ch-share__search">
          <SearchIcon size={14} />
          <input
            type="text"
            value={view.query}
            onChange={(e) =>
              void rpc('ui.chat_add_members_query', { query: e.target.value }).catch(() => {})
            }
            placeholder={t('chNewSearch')}
            className="ch-share__search-in"
          />
        </label>
        <div className="ch-fwd-list">
          {view.items.map((user) => {
            const picked = view.picked.some((p) => p.id === user.id);
            return (
              <button
                key={user.id}
                type="button"
                disabled={view.busy || (!picked && view.mode === 'members' && count >= view.limit)}
                onClick={() => void rpc('ui.chat_add_members_toggle', { user }).catch(() => {})}
                className={picked ? 'ch-fwd-row is-picked' : 'ch-fwd-row'}
              >
                <Avatar src={user.avatar_url} alt={user.name} size={32} />
                <span className="ch-fwd-row__name">
                  <StyledNick userId={user.id} name={user.name} compact />
                </span>
                {picked && (
                  <span className="ch-fwd-row__check">
                    <CheckIcon size={13} />
                  </span>
                )}
              </button>
            );
          })}
          {view.items.length === 0 && !view.loading && !view.searching && (
            <div className="ch-share__empty">{t('chNewNobody')}</div>
          )}
        </div>
        {view.error && <p className="ch-modal__err">{t(chatErrorKey(view.error))}</p>}
        <div className="ch-modal__acts">
          <button
            type="button"
            disabled={view.busy}
            onClick={close}
            className="ch-btn ch-btn--ghost"
          >
            {t('chThCancel')}
          </button>
          <button
            type="button"
            disabled={view.busy || count === 0}
            onClick={() => void rpc('ui.chat_add_members_submit').catch(() => {})}
            className="ch-btn ch-btn--accent"
          >
            {count > 0 ? t('chThInfoAddPicked', { n: count }) : t('chThInfoAdd')}
          </button>
        </div>
      </div>
    </Modal>
  );
});
