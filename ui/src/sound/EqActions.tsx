import { type FormEvent, memo, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import {
  CheckIcon,
  Chip,
  CloseIcon,
  DownloadIcon,
  IconButton,
  PlusIcon,
  RotateCcwIcon,
  UploadIcon,
} from '../ui';

export type EqForm = 'save' | 'import' | 'export';

export const EqActions = memo(function EqActions({
  form,
  onForm,
}: {
  form: EqForm | null;
  onForm: (form: EqForm | null) => void;
}) {
  const t = useT();
  const changed = useSlice('sound.eq', (s) => s?.changed ?? false);
  const limited = useSlice('sound.presets', (s) => s?.full ?? false);
  const limit = useSlice('sound.catalog', (c) => c?.eq.custom_limit ?? 0);
  const flip = (next: EqForm) => onForm(form === next ? null : next);

  return (
    <div data-ui="sound-eq-actions" className="sound-acts">
      {changed && (
        <IconButton
          variant="ghost"
          size="sm"
          round
          title={t('sndEqReset')}
          aria-label={t('sndEqReset')}
          icon={<RotateCcwIcon size={14} />}
          onClick={() => void rpc('sound.reset_eq').catch(() => {})}
        />
      )}
      <IconButton
        variant="ghost"
        size="sm"
        round
        active={form === 'import'}
        aria-pressed={form === 'import'}
        title={t('sndEqImport')}
        aria-label={t('sndEqImport')}
        icon={<DownloadIcon size={14} />}
        onClick={() => flip('import')}
      />
      <IconButton
        variant="ghost"
        size="sm"
        round
        active={form === 'export'}
        aria-pressed={form === 'export'}
        title={t('sndEqExport')}
        aria-label={t('sndEqExport')}
        icon={<UploadIcon size={14} />}
        onClick={() => flip('export')}
      />
      <Chip
        className="snd-chip"
        disabled={limited}
        title={limited ? t('sndEqPresetLimit', { count: limit }) : t('sndEqSaveAs')}
        icon={<PlusIcon size={12} />}
        label={t('sndEqSaveAs')}
        onClick={() => onForm('save')}
      />
    </div>
  );
});

export const SavePresetForm = memo(function SavePresetForm({ onDone }: { onDone: () => void }) {
  const t = useT();
  const nameMax = useSlice('sound.catalog', (c) => c?.eq.name_max ?? 24);
  const [name, setName] = useState('');
  const ready = name.trim().length > 0;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (!ready) return;
    void rpc('sound.save_eq_preset', { name })
      .then(onDone)
      .catch(() => {});
  };

  return (
    <form data-ui="sound-eq-save" className="sound-acts" onSubmit={submit}>
      <input
        autoFocus
        value={name}
        maxLength={nameMax}
        placeholder={t('sndEqSavePlaceholder')}
        aria-label={t('sndEqSavePlaceholder')}
        className="sound-field sound-field--name"
        onChange={(event) => setName(event.target.value)}
      />
      <IconButton
        type="submit"
        variant="primary"
        size="sm"
        round
        disabled={!ready}
        title={t('sndEqSave')}
        aria-label={t('sndEqSave')}
        icon={<CheckIcon size={14} />}
      />
      <IconButton
        variant="ghost"
        size="sm"
        round
        title={t('cancel')}
        aria-label={t('cancel')}
        icon={<CloseIcon size={13} />}
        onClick={onDone}
      />
    </form>
  );
});
