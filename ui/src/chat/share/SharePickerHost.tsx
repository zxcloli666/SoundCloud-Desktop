import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatShareTargetView } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CheckIcon, Modal, RadioIcon, SearchIcon, SendIcon } from '../../ui';
import { ConversationAvatar } from '../ConversationAvatar';
import { EmbedCard } from '../embeds/EmbedCard';
import { chatErrorKey } from '../format';

function targetTitle(target: ChatShareTargetView, t: ReturnType<typeof useT>): string {
  if (target.is_room) return target.title?.trim() || t('chShareRoom');
  if (target.kind === 'self') return t('chShareSaved');
  if (target.kind === 'public') return t('chPubTitle');
  return target.title?.trim() || t('chShareUntitled');
}

export const SharePickerHost = memo(function SharePickerHost() {
  const t = useT();
  const share = useSlice('ui.chat_share', (s) => s);
  const [commentState, setCommentState] = useState({ session: -1, text: '' });
  const session = share?.session ?? -1;
  const comment = commentState.session === session ? commentState.text : '';

  if (!share?.open || !share.embed) return null;

  const close = () => void rpc('ui.chat_share_close').catch(() => {});
  const send = () => {
    void rpc('ui.chat_share_send', { comment: comment.trim() || null }).catch(() => {});
  };

  const count = share.selected.length;

  return (
    <Modal open onClose={close} title={t('chShareTitle')} closeLabel={t('chCancel')} width={440}>
      <div data-ui="chat-share" className="ch-share">
        <div className="ch-share__preview">
          <EmbedCard embed={share.embed} compact />
        </div>

        <label className="ch-share__search">
          <SearchIcon size={14} />
          <input
            type="text"
            value={share.query}
            onChange={(e) =>
              void rpc('ui.chat_share_query', { query: e.target.value }).catch(() => {})
            }
            placeholder={t('chShareSearch')}
            className="ch-share__search-in"
          />
        </label>

        {share.targets.length === 0 ? (
          <div className="ch-share__empty">
            {share.query.trim() ? t('chShareNoMatch') : t('chShareEmpty')}
          </div>
        ) : (
          <div className="ch-share__grid">
            {share.targets.map((target) => {
              const picked = share.selected.includes(target.id);
              const label = targetTitle(target, t);
              return (
                <button
                  key={target.id}
                  type="button"
                  disabled={share.busy}
                  onClick={() =>
                    void rpc('ui.chat_share_toggle', { conv: target.id }).catch(() => {})
                  }
                  className={picked ? 'ch-share__tile is-picked' : 'ch-share__tile'}
                >
                  <span className="ch-share__tile-av">
                    {target.is_room ? (
                      <span
                        className="ch-av-tile ch-av-tile--accent"
                        style={{ width: 44, height: 44 }}
                      >
                        <RadioIcon size={18} />
                      </span>
                    ) : (
                      <ConversationAvatar
                        id={target.id}
                        kind={target.kind}
                        src={target.avatar}
                        name={label}
                        size={44}
                      />
                    )}
                    {picked && (
                      <span className="ch-share__tile-check">
                        <CheckIcon size={11} />
                      </span>
                    )}
                  </span>
                  <span className="ch-share__tile-name">{label}</span>
                </button>
              );
            })}
          </div>
        )}

        <input
          type="text"
          value={comment}
          disabled={share.busy}
          onChange={(e) => setCommentState({ session, text: e.target.value })}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && count > 0 && !share.busy) {
              e.preventDefault();
              send();
            }
          }}
          placeholder={t('chShareComment')}
          className="ch-share__comment"
        />

        {share.error && <p className="ch-modal__err">{t(chatErrorKey(share.error))}</p>}

        <div className="ch-modal__acts">
          <button
            type="button"
            disabled={share.busy}
            onClick={close}
            className="ch-btn ch-btn--ghost"
          >
            {t('chCancel')}
          </button>
          <button
            type="button"
            disabled={share.busy || count === 0}
            onClick={send}
            className="ch-btn ch-btn--accent"
          >
            <SendIcon size={13} />
            <span>{count > 0 ? t('chShareSendCount', { count }) : t('chShareSend')}</span>
          </button>
        </div>
      </div>
    </Modal>
  );
});
