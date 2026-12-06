import { memo, useEffect, useRef, useState } from 'react';
import { useT } from '../../i18n';
import { CheckIcon, CloseIcon } from '../../ui';

export const PlaylistNameInput = memo(function PlaylistNameInput({
  initial,
  onSubmit,
  onCancel,
}: {
  initial: string;
  onSubmit: (title: string) => void;
  onCancel: () => void;
}) {
  const t = useT();
  const [value, setValue] = useState(initial);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    inputRef.current?.focus();
    inputRef.current?.select();
  }, []);

  const trimmed = value.trim();

  return (
    <form
      onSubmit={(e) => {
        e.preventDefault();
        if (trimmed) onSubmit(trimmed);
      }}
      className="loc-name-form"
    >
      <input
        ref={inputRef}
        type="text"
        value={value}
        onChange={(e) => setValue(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === 'Escape') {
            e.stopPropagation();
            onCancel();
          }
        }}
        placeholder={t('locPlaylistName')}
        maxLength={80}
        className="loc-name-form__input"
      />
      <button
        type="submit"
        disabled={!trimmed}
        aria-label={t('locSave')}
        className="loc-name-form__ok"
      >
        <CheckIcon size={13} />
      </button>
      <button
        type="button"
        onClick={onCancel}
        aria-label={t('cancel')}
        className="loc-name-form__no"
      >
        <CloseIcon size={13} />
      </button>
    </form>
  );
});
