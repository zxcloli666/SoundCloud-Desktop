import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { goBack } from '../router';
import { Button, Modal } from '../ui';
import './PlaylistDialogs.css';

export { DuplicatesModal } from './PlaylistDuplicatesModal';

export const EditPlaylistModal = memo(function EditPlaylistModal({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const t = useT();
  const initialTitle = useSlice('ui.playlist_hero', (h) => h?.title ?? '');
  const initialDesc = useSlice('ui.playlist_curator', (c) => c?.description ?? '');
  const [title, setTitle] = useState(initialTitle);
  const [description, setDescription] = useState(initialDesc);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (open) {
      setTitle(initialTitle);
      setDescription(initialDesc);
      setSaving(false);
    }
  }, [open, initialTitle, initialDesc]);

  const nextTitle = title.trim();
  const nextDesc = description.trim();
  const changed = nextTitle !== initialTitle || nextDesc !== initialDesc.trim();
  const canSave = nextTitle.length > 0 && changed && !saving;

  const submit = async () => {
    if (!canSave) return;
    setSaving(true);
    try {
      await rpc('ui.playlist_edit', { title: nextTitle, description: nextDesc });
      onClose();
    } finally {
      setSaving(false);
    }
  };

  return (
    <Modal
      open={open}
      title={t('plEdit')}
      closeLabel={t('close')}
      onClose={onClose}
      width={440}
      footer={
        <>
          <Button variant="ghost" size="md" onClick={onClose}>
            {t('cancel')}
          </Button>
          <Button variant="primary" size="md" disabled={!canSave} onClick={() => void submit()}>
            {saving ? t('plSaving') : t('plSave')}
          </Button>
        </>
      }
    >
      <form
        className="pl-form"
        onSubmit={(e) => {
          e.preventDefault();
          void submit();
        }}
      >
        <label className="pl-field">
          <span className="pl-field__lbl">{t('plTitleLabel')}</span>
          <input
            type="text"
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder={t('plPlaylistName')}
            disabled={saving}
            className="pl-field__in"
          />
        </label>
        <label className="pl-field">
          <span className="pl-field__lbl">{t('plDescLabel')}</span>
          <textarea
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            placeholder={t('plDescPlaceholder')}
            rows={4}
            disabled={saving}
            className="pl-field__in pl-field__area"
          />
        </label>
      </form>
    </Modal>
  );
});

export const DeletePlaylistModal = memo(function DeletePlaylistModal({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const t = useT();
  const title = useSlice('ui.playlist_hero', (h) => h?.title ?? '');
  const [busy, setBusy] = useState(false);

  const confirm = async () => {
    setBusy(true);
    try {
      await rpc('ui.playlist_delete');
      onClose();
      goBack();
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal
      open={open}
      title={t('plDelete')}
      closeLabel={t('close')}
      onClose={onClose}
      width={380}
      footer={
        <>
          <Button variant="ghost" size="md" onClick={onClose}>
            {t('cancel')}
          </Button>
          <Button variant="warn" size="md" disabled={busy} onClick={() => void confirm()}>
            {busy ? t('plSaving') : t('plDelete')}
          </Button>
        </>
      }
    >
      <p className="pl-del-msg">{t('plDeleteConfirm', { title })}</p>
    </Modal>
  );
});

export const SharePlaylistModal = memo(function SharePlaylistModal({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const t = useT();
  const title = useSlice('ui.playlist_hero', (h) => h?.title ?? '');
  const permalink = useSlice('ui.playlist_hero', (h) => h?.permalinkUrl ?? '');
  const convs = useSlice('chat.list', (l) => l?.ids ?? []);
  const [sentTo, setSentTo] = useState<string | null>(null);

  const send = async (id: string) => {
    if (!permalink) return;
    setSentTo(id);
    await rpc('chat.compose_text', {
      conv: id,
      text: permalink,
      caret: permalink.length,
    }).catch(() => {});
    await rpc('chat.compose_send', { conv: id }).catch(() => {});
    onClose();
  };

  return (
    <Modal
      open={open}
      title={t('shareAction')}
      subtitle={title}
      closeLabel={t('close')}
      onClose={onClose}
      width={400}
    >
      <div className="pl-share-list">
        {convs.length === 0 ? (
          <p className="pl-del-msg">{permalink}</p>
        ) : (
          convs.slice(0, 12).map((id) => (
            <button
              key={id}
              type="button"
              disabled={sentTo === id}
              onClick={() => void send(id)}
              className="pl-share-row"
            >
              <span className="pl-share-row__name">{id}</span>
            </button>
          ))
        )}
      </div>
    </Modal>
  );
});
