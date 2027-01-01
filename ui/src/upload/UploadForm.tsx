import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { Visibility } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  AudioLinesIcon,
  Button,
  CloseIcon,
  GlobeIcon,
  ImagePlusIcon,
  LockIcon,
  ShieldIcon,
  UploadIcon,
} from '../ui';
import './UploadDialog.css';

function AudioPicker({ onPick }: { onPick: () => void }) {
  const t = useT();
  return (
    <button type="button" onClick={onPick} className="up-picker">
      <span className="up-picker__ico">
        <UploadIcon size={22} />
      </span>
      <span className="up-picker__title">{t('upChooseAudio')}</span>
      <span className="up-picker__sub">{t('upFormats')}</span>
    </button>
  );
}

function FileCard({ name, onChange }: { name: string; onChange: () => void }) {
  const t = useT();
  return (
    <div className="up-file">
      <span className="up-file__ico">
        <AudioLinesIcon size={16} />
      </span>
      <span className="up-file__name">{name}</span>
      <button type="button" onClick={onChange} className="up-file__btn">
        {t('upChange')}
      </button>
    </div>
  );
}

function ArtworkTile({
  name,
  onPick,
  onClear,
}: {
  name: string | null;
  onPick: () => void;
  onClear: () => void;
}) {
  const t = useT();
  return (
    <div className="up-art-wrap">
      <button
        type="button"
        onClick={onPick}
        title={name ?? t('upAddArtwork')}
        className={name ? 'up-art is-set' : 'up-art'}
      >
        <ImagePlusIcon size={20} />
        <span className="up-art__label">{name ?? t('upAddArtwork')}</span>
      </button>
      {name && (
        <button
          type="button"
          onClick={onClear}
          aria-label={t('upRemoveArtwork')}
          data-scheme="dark"
          className="up-art__clear"
        >
          <CloseIcon size={10} />
        </button>
      )}
    </div>
  );
}

function PrivacySwitch({
  value,
  onChange,
}: {
  value: Visibility;
  onChange: (next: Visibility) => void;
}) {
  const t = useT();
  return (
    <div className="up-privacy" role="radiogroup">
      <button
        type="button"
        role="radio"
        aria-checked={value === 'public'}
        onClick={() => onChange('public')}
        className={value === 'public' ? 'up-privacy__opt is-on' : 'up-privacy__opt'}
      >
        <GlobeIcon size={13} />
        <span>{t('upSharingPublic')}</span>
      </button>
      <button
        type="button"
        role="radio"
        aria-checked={value === 'private'}
        onClick={() => onChange('private')}
        className={value === 'private' ? 'up-privacy__opt is-on' : 'up-privacy__opt'}
      >
        <LockIcon size={13} />
        <span>{t('upSharingPrivate')}</span>
      </button>
    </div>
  );
}

export const UploadForm = memo(function UploadForm({
  onCancel,
  onUploadStart,
}: {
  onCancel: () => void;
  onUploadStart?: (sharing: Visibility) => void;
}) {
  const t = useT();
  const audio = useSlice('library.upload_draft', (d) => d?.audio ?? null);
  const artwork = useSlice('library.upload_draft', (d) => d?.artwork ?? null);
  const suggestedTitle = useSlice('library.upload_draft', (d) => d?.title ?? null);
  const [title, setTitle] = useState('');
  const [genre, setGenre] = useState('');
  const [tagsText, setTagsText] = useState('');
  const [tags, setTags] = useState<string[]>([]);
  const [description, setDescription] = useState('');
  const [sharing, setSharing] = useState<Visibility>('public');
  const [submitting, setSubmitting] = useState(false);

  useEffect(() => {
    if (suggestedTitle && !title.trim()) {
      setTitle(suggestedTitle);
    }
  }, [suggestedTitle, title]);

  const onTagsChange = (raw: string) => {
    setTagsText(raw);
    if (!raw.trim()) {
      setTags([]);
      return;
    }
    void rpc('library.tags_split', { text: raw })
      .then((list) => setTags(list))
      .catch(() => {});
  };

  const pickAudio = () => {
    void rpc('library.upload_audio_pick', {
      dialog: { title: t('upChooseAudio'), label: t('upAudioFiles') },
    }).catch(() => {});
  };

  const pickArtwork = () => {
    void rpc('library.upload_artwork_pick', {
      dialog: { title: t('upAddArtwork'), label: t('upImages') },
    }).catch(() => {});
  };

  if (!audio) return <AudioPicker onPick={pickAudio} />;

  const canUpload = title.trim().length > 0 && !submitting;

  const submit = async () => {
    if (!canUpload) return;
    setSubmitting(true);
    try {
      const parsed = tagsText.trim()
        ? await rpc('library.tags_split', { text: tagsText }).catch(() => tags)
        : [];
      onUploadStart?.(sharing);
      await rpc('library.upload_start', {
        title: title.trim(),
        description,
        genre,
        tags: parsed,
        sharing,
      });
    } catch {
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <form
      className="up-form"
      onSubmit={(e) => {
        e.preventDefault();
        void submit();
      }}
    >
      <FileCard name={audio} onChange={pickAudio} />
      <div className="up-row">
        <ArtworkTile
          name={artwork}
          onPick={pickArtwork}
          onClear={() => void rpc('library.upload_artwork_drop').catch(() => {})}
        />
        <div className="up-row__main">
          <label className="up-field">
            <span className="up-label">{t('upTitleLabel')}</span>
            <input
              type="text"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              className="up-input"
              maxLength={200}
              autoFocus
            />
          </label>
          <PrivacySwitch value={sharing} onChange={setSharing} />
        </div>
      </div>

      <div className="up-grid">
        <label className="up-field">
          <span className="up-label">{t('upGenreLabel')}</span>
          <input
            type="text"
            value={genre}
            onChange={(e) => setGenre(e.target.value)}
            placeholder={t('upGenrePlaceholder')}
            className="up-input"
            maxLength={100}
          />
        </label>
        <label className="up-field">
          <span className="up-label">{t('upTagsLabel')}</span>
          <input
            type="text"
            value={tagsText}
            onChange={(e) => onTagsChange(e.target.value)}
            placeholder={t('upTagsPlaceholder')}
            className="up-input"
          />
        </label>
      </div>

      {tags.length > 0 && (
        <div className="up-tags">
          {tags.map((tag) => (
            <span key={tag} className="up-tag">
              #{tag}
            </span>
          ))}
        </div>
      )}

      <label className="up-field">
        <span className="up-label">{t('upDescLabel')}</span>
        <textarea
          value={description}
          onChange={(e) => setDescription(e.target.value)}
          placeholder={t('upDescPlaceholder')}
          rows={3}
          className="up-input up-textarea"
        />
      </label>

      <div className="up-rights">
        <span className="up-rights__ico">
          <ShieldIcon size={14} />
        </span>
        <p className="up-rights__text">{t('upRights')}</p>
      </div>

      <div className="up-actions">
        <Button variant="ghost" size="md" onClick={onCancel}>
          {t('cancel')}
        </Button>
        <Button
          type="submit"
          variant="primary"
          size="md"
          disabled={!canUpload}
          icon={<UploadIcon size={14} />}
        >
          {t('upStart')}
        </Button>
      </div>
    </form>
  );
});
