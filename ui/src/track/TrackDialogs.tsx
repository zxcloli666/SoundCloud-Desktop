import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { goBack } from '../router';
import { Button, Input, Modal } from '../ui';

function splitTagsInput(raw: string): string[] {
  return raw
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean);
}

export const EditTrackModal = memo(function EditTrackModal({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const t = useT();
  const hero = useSlice('ui.track_hero', (h) => h);
  const [title, setTitle] = useState('');
  const [genre, setGenre] = useState('');
  const [tagsRaw, setTagsRaw] = useState('');
  const [description, setDescription] = useState('');
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!open || !hero) return;
    setTitle(hero.raw_title || hero.title);
    setGenre(hero.genre ?? '');
    setTagsRaw(hero.tags.join(', '));
    setDescription(hero.description ?? '');
  }, [open, hero]);

  const tags = splitTagsInput(tagsRaw);
  const canSave = title.trim().length > 0 && !saving;

  const save = () => {
    if (!canSave) return;
    setSaving(true);
    void rpc('ui.track_edit', {
      title: title.trim(),
      genre: genre.trim(),
      description: description.trim(),
      tags,
    })
      .then(() => onClose())
      .catch(() => {})
      .finally(() => setSaving(false));
  };

  return (
    <Modal
      open={open}
      title={t('trEdit')}
      closeLabel={t('close')}
      onClose={onClose}
      footer={
        <>
          <Button variant="ghost" size="md" onClick={onClose}>
            {t('cancel')}
          </Button>
          <Button variant="primary" size="md" disabled={!canSave} onClick={save}>
            {saving ? t('plSaving') : t('plSave')}
          </Button>
        </>
      }
    >
      <div className="tr-dialog-form">
        <label className="tr-dialog-field">
          <span>{t('plTitleLabel')}</span>
          <Input
            value={title}
            maxLength={200}
            onChange={setTitle}
            placeholder={t('trTitlePlaceholder')}
          />
        </label>
        <label className="tr-dialog-field">
          <span>{t('trGenre')}</span>
          <Input
            value={genre}
            maxLength={100}
            onChange={setGenre}
            placeholder={t('trGenrePlaceholder')}
          />
        </label>
        <label className="tr-dialog-field">
          <span>{t('trTags')}</span>
          <Input value={tagsRaw} onChange={setTagsRaw} placeholder={t('trTagsPlaceholder')} />
          {tags.length > 0 && (
            <div className="tr-dialog-tags">
              {tags.map((tag, i) => (
                <span key={`${tag}-${i}`} className="tr-tag">
                  #{tag}
                </span>
              ))}
            </div>
          )}
        </label>
        <label className="tr-dialog-field">
          <span>{t('plDescLabel')}</span>
          <textarea
            rows={4}
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            onKeyDown={(e) => {
              if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
                e.preventDefault();
                save();
              }
            }}
            placeholder={t('trDescPlaceholder')}
            className="tr-dialog-area"
          />
        </label>
      </div>
    </Modal>
  );
});

export const DeleteTrackModal = memo(function DeleteTrackModal({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const t = useT();
  const title = useSlice('ui.track_hero', (h) => h?.title ?? '');
  const [busy, setBusy] = useState(false);

  const confirm = () => {
    if (busy) return;
    setBusy(true);
    void rpc('ui.track_delete')
      .then(() => {
        onClose();
        goBack();
      })
      .catch(() => {})
      .finally(() => setBusy(false));
  };

  return (
    <Modal
      open={open}
      title={t('trDelete')}
      closeLabel={t('close')}
      onClose={onClose}
      footer={
        <>
          <Button variant="ghost" size="md" onClick={onClose}>
            {t('cancel')}
          </Button>
          <Button variant="warn" size="md" disabled={busy} onClick={confirm}>
            {t('trDelete')}
          </Button>
        </>
      }
    >
      <p className="tr-dialog-confirm">{t('trDeleteConfirm', { title })}</p>
    </Modal>
  );
});
