import { memo, useMemo, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { ChatNewChatUiView, UserRef } from '../core/gen/rpc';
import { useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import {
  Avatar,
  BookmarkIcon,
  Button,
  CheckIcon,
  CloseIcon,
  Modal,
  SearchIcon,
  Skeleton,
} from '../ui';
import { chatErrorKey } from './format';

const TITLE_MAX = 64;
const EMPTY_PEOPLE: ReadonlyArray<UserRef> = [];

const NewChatBody = memo(function NewChatBody({ state }: { state: ChatNewChatUiView }) {
  const t = useT();
  const people = useSlice('ui.chat_people', (p) => p?.items ?? EMPTY_PEOPLE);
  const loading = useSlice('ui.chat_people', (p) => p?.loading ?? false);
  const searching = useSlice('ui.chat_people', (p) => p?.searching ?? false);

  const [query, setQuery] = useState('');
  const [title, setTitle] = useState('');

  const { picked, is_group: isGroup, full, can_submit: canSubmit, busy, error } = state;
  const pickedIds = useMemo(() => new Set(picked.map((p) => p.id)), [picked]);

  const onQuery = (next: string) => {
    setQuery(next);
    void rpc('ui.chat_people_query', { query: next }).catch(() => {});
  };

  const toggle = (person: UserRef) => {
    void rpc('ui.chat_new_toggle', { user: person }).catch(() => {});
  };

  const createSaved = () => {
    if (busy) return;
    void rpc('ui.chat_new_saved').catch(() => {});
  };

  const start = () => {
    if (!canSubmit || busy) return;
    void rpc('ui.chat_new_create', { title: title.trim() || null }).catch(() => {});
  };

  return (
    <div className="ch-modal-body">
      <label className="ch-search">
        <SearchIcon size={15} />
        <input
          autoFocus
          value={query}
          onChange={(event) => onQuery(event.target.value)}
          placeholder={t('chNewSearch')}
          className="ch-search__input"
        />
        {query && (
          <button
            type="button"
            onClick={() => onQuery('')}
            aria-label={t('chClear')}
            className="ch-search__clear"
          >
            <CloseIcon size={11} />
          </button>
        )}
      </label>

      {picked.length > 0 && (
        <div className="ch-picked">
          {picked.map((person) => (
            <button
              key={person.id}
              type="button"
              disabled={busy}
              onClick={() => toggle(person)}
              title={t('chNewRemove')}
              className="ch-picked__chip"
            >
              <Avatar src={person.avatar_url} alt={person.name} size={24} />
              <span
                className="sc-nick-clip-host"
                style={{ maxWidth: 120, overflow: 'hidden', textOverflow: 'ellipsis' }}
              >
                <StyledNick userId={person.id} name={person.name} compact />
              </span>
              <CloseIcon size={10} />
            </button>
          ))}
        </div>
      )}

      {isGroup && (
        <input
          value={title}
          maxLength={TITLE_MAX}
          disabled={busy}
          onChange={(event) => setTitle(event.target.value)}
          placeholder={t('chNewGroupName')}
          className="ch-textarea"
          style={{ height: 40, padding: '0 14px' }}
        />
      )}

      <div className="ch-people-list">
        {picked.length === 0 && !query && (
          <button type="button" disabled={busy} onClick={createSaved} className="ch-person-row">
            <span className="ch-av-tile ch-av-tile--accent" style={{ width: 38, height: 38 }}>
              <BookmarkIcon size={16} />
            </span>
            <span style={{ fontSize: 13.5, fontWeight: 600, color: 'rgb(var(--ink) / 0.85)' }}>
              {t('chSaved')}
            </span>
          </button>
        )}

        <p className="ch-people-label">{t(searching ? 'chNewPeople' : 'chNewFollowing')}</p>

        {loading &&
          Array.from({ length: 4 }, (_, i) => (
            <div key={i} className="ch-person-row">
              <Skeleton circle width={38} height={38} />
              <Skeleton width="35%" height={12} />
            </div>
          ))}

        {!loading && people.length === 0 && (
          <p className="ch-card__hint" style={{ padding: '20px 10px', textAlign: 'center' }}>
            {t('chNewNobody')}
          </p>
        )}

        {people.map((person) => {
          const on = pickedIds.has(person.id);
          return (
            <button
              key={person.id}
              type="button"
              aria-pressed={on}
              disabled={busy || (full && !on)}
              onClick={() => toggle(person)}
              className="ch-person-row"
            >
              <Avatar src={person.avatar_url} alt={person.name} size={38} />
              <span
                className="sc-nick-clip-host"
                style={{
                  minWidth: 0,
                  flex: 1,
                  overflow: 'hidden',
                  textOverflow: 'ellipsis',
                  whiteSpace: 'nowrap',
                  fontSize: 13.5,
                  fontWeight: 600,
                  color: 'rgb(var(--ink) / 0.85)',
                }}
              >
                <StyledNick userId={person.id} name={person.name} compact />
              </span>
              <span className={on ? 'ch-person-row__check is-on' : 'ch-person-row__check'}>
                {on && <CheckIcon size={12} />}
              </span>
            </button>
          );
        })}
      </div>

      {error && <p className="ch-card__err">{t(chatErrorKey(error))}</p>}
      <Button variant="primary" size="md" disabled={!canSubmit || busy} onClick={start}>
        {isGroup ? t('chNewCreateGroup', { n: picked.length }) : t('chNewWrite')}
      </Button>
    </div>
  );
});

export const NewChatSheet = memo(function NewChatSheet() {
  const t = useT();
  const state = useSlice('ui.chat_modals', (m) => m?.new_chat ?? null);
  const close = () => {
    if (state?.busy) return;
    void rpc('ui.chat_close_new').catch(() => {});
  };

  return (
    <Modal
      open={state?.open ?? false}
      width={440}
      locked={state?.busy ?? false}
      title={t('chNewTitle')}
      closeLabel={t('chCancel')}
      onClose={close}
    >
      {state && <NewChatBody key={state.session} state={state} />}
    </Modal>
  );
});
