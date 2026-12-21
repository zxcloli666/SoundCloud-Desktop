import { type KeyboardEvent, memo, useRef, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { PencilIcon } from '../../ui';

const TITLE_MAX = 80;

function TitleEditor({
  initial,
  onDone,
}: {
  initial: string;
  onDone: (next: string | null) => void;
}) {
  const t = useT();
  const [draft, setDraft] = useState(initial);
  const closedRef = useRef(false);

  const finish = (keep: boolean) => {
    if (closedRef.current) return;
    closedRef.current = true;
    const trimmed = draft.trim();
    onDone(keep && trimmed !== initial.trim() ? trimmed : null);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key !== 'Enter' && event.key !== 'Escape') return;
    event.stopPropagation();
    finish(event.key === 'Enter');
  };

  return (
    <input
      autoFocus
      value={draft}
      maxLength={TITLE_MAX}
      placeholder={t('chRmTitlePlaceholder')}
      aria-label={t('chRmRename')}
      onChange={(event) => setDraft(event.target.value)}
      onKeyDown={onKeyDown}
      onBlur={() => finish(true)}
      onFocus={(event) => event.target.select()}
      className="ch-rm-title-input"
    />
  );
}

export const RoomTitle = memo(function RoomTitle() {
  const t = useT();
  const title = useSlice('ui.chat_room_header', (h) => h?.title ?? null);
  const hostName = useSlice('ui.chat_room_header', (h) => h?.host_name ?? '');
  const editable = useSlice('ui.chat_room_header', (h) => h?.title_editable ?? false);
  const [editing, setEditing] = useState(false);

  const shown = title ?? t('chRmUntitled', { name: hostName });

  if (editing) {
    return (
      <TitleEditor
        initial={title ?? ''}
        onDone={(next) => {
          setEditing(false);
          if (next !== null) {
            void rpc('ui.chat_room_rename', { title: next }).catch(() => {});
          }
        }}
      />
    );
  }

  if (!editable) {
    return <p className="ch-rm-title">{shown}</p>;
  }

  return (
    <button
      type="button"
      title={t('chRmRename')}
      onClick={() => setEditing(true)}
      className="ch-rm-title-btn"
    >
      <span className={title ? 'ch-rm-title' : 'ch-rm-title is-placeholder'}>{shown}</span>
      <span className="ch-rm-title-btn__ico">
        <PencilIcon size={12} />
      </span>
    </button>
  );
});
