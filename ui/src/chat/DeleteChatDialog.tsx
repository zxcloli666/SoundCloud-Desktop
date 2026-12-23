import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { DeleteScope } from '../core/gen/rpc';
import { useT } from '../i18n';
import { navigate, useRoute } from '../router';
import { Button, Modal, TrashIcon } from '../ui';
import { chatErrorKey, STAR_CHAT_ID } from './format';

export const DeleteChatDialog = memo(function DeleteChatDialog() {
  const t = useT();
  const target = useSlice('ui.chat_modals', (m) =>
    m?.delete_target && m.delete_target.id !== STAR_CHAT_ID ? m.delete_target : null,
  );
  const route = useRoute();
  const busy = target?.busy ?? false;
  const error = target?.error ? t(chatErrorKey(target.error)) : null;

  const close = () => {
    if (busy) return;
    void rpc('ui.chat_close_delete').catch(() => {});
  };

  const remove = async (scope: DeleteScope) => {
    if (!target || busy) return;
    const convId = target.id;
    const removed = await rpc('ui.chat_delete_confirm', { conv: convId, scope }).catch(() => false);
    if (removed && route.kind === 'chats' && route.id === convId) {
      navigate('/chats');
    }
  };

  const name =
    target?.kind === 'self'
      ? t('chSaved')
      : target?.kind === 'public'
        ? t('chPubTitle')
        : target?.title?.trim() ||
          (target?.kind === 'group' ? t('chUntitledGroup') : t('chUnknown'));

  return (
    <Modal
      open={target !== null}
      width={380}
      locked={busy}
      closeLabel={t('chCancel')}
      onClose={close}
    >
      {target && (
        <div className="ch-del-stack">
          <div className="ch-del-ico">
            <TrashIcon size={20} />
          </div>
          <h3 className="ch-card__title">{t('chDelTitle', { name })}</h3>
          {error && <p className="ch-card__err">{error}</p>}
          <div className="ch-del-acts">
            {target.can_delete_for_everyone && (
              <Button
                variant="danger"
                size="md"
                disabled={busy}
                onClick={() => void remove('everyone')}
              >
                {t('chDelForEveryone')}
              </Button>
            )}
            <Button variant="default" size="md" disabled={busy} onClick={() => void remove('me')}>
              {t('chDelForMe')}
            </Button>
            <Button variant="ghost" size="md" disabled={busy} onClick={close}>
              {t('chCancel')}
            </Button>
          </div>
        </div>
      )}
    </Modal>
  );
});
