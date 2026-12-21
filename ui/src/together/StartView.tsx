import { memo, useCallback, useState } from 'react';
import { RpcFailure, rpc, useSlice } from '../core';
import type { RoomAccess } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  ArrowRightIcon,
  ChevronRightIcon,
  GlobeIcon,
  LoaderIcon,
  LockIcon,
  UsersIcon,
} from '../ui';
import { AccessChoice } from './AccessChoice';
import { CodeInput } from './CodeInput';
import { CODE_LENGTH, roomErrorKey } from './errors';

type Busy = 'host' | 'join' | null;

export const StartView = memo(function StartView() {
  const t = useT();
  const connecting = useSlice('ui.together_shell', (s) => s?.connecting ?? false);
  const access = useSlice('ui.together_shell', (s) => s?.access ?? 'private');
  const openAvailable = useSlice('ui.together_shell', (s) => s?.open_available ?? true);
  const openCount = useSlice('ui.together_shell', (s) => s?.open_count ?? 0);
  const roomError = useSlice('ui.together_shell', (s) => s?.error ?? null);

  const [code, setCode] = useState('');
  const [busy, setBusy] = useState<Busy>(null);
  const [localError, setLocalError] = useState<string | null>(null);

  const goPublic = openAvailable && access === 'public';

  const setAccess = useCallback((next: RoomAccess) => {
    void rpc('settings.patch', { room_access: next }).catch(() => {});
  }, []);

  const createRoom = useCallback(() => {
    setBusy('host');
    setLocalError(null);
    void rpc('rooms.clear_error').catch(() => {});
    void rpc('rooms.create', { public: goPublic, title: null })
      .catch((err: unknown) => {
        if (err instanceof RpcFailure && err.message) setLocalError(err.message);
        else setLocalError(t('tgErrGeneric'));
      })
      .finally(() => setBusy(null));
  }, [goPublic, t]);

  const onPasteText = useCallback((raw: string) => {
    setLocalError(null);
    void rpc('ui.together_parse_code', { input: raw })
      .then((parsed) => {
        if (parsed) setCode(parsed);
      })
      .catch(() => {});
  }, []);

  const joinRoom = useCallback(() => {
    if (code.length !== CODE_LENGTH) return;
    setBusy('join');
    setLocalError(null);
    void rpc('rooms.clear_error').catch(() => {});
    void rpc('ui.together_join_code', { input: code })
      .catch((err: unknown) => {
        if (err instanceof RpcFailure && err.message) setLocalError(err.message);
        else setLocalError(t('tgErrGeneric'));
      })
      .finally(() => setBusy(null));
  }, [code, t]);

  const errorText = localError ?? (roomError ? t(roomErrorKey(roomError) as MessageKey) : null);

  return (
    <div className="tg-start">
      <div className="tg-start__hero">
        <div className="tg-start__orb" aria-hidden="true">
          <span className="tg-start__ring tg-start__ring--outer" />
          <span className="tg-start__ring tg-start__ring--inner" />
          <span className="tg-start__orb-core">
            <UsersIcon size={20} />
          </span>
        </div>
        <p className="tg-start__title">{t('tgTitle')}</p>
        <p className="tg-start__pitch">{t('tgPitch')}</p>
      </div>

      {openAvailable && (
        <AccessChoice value={access} onChange={setAccess} disabled={busy !== null || connecting} />
      )}

      <button
        type="button"
        disabled={busy !== null || connecting}
        onClick={createRoom}
        className="tg-start__cta"
      >
        {busy === 'host' ? (
          <LoaderIcon size={15} className="tg-spin" />
        ) : goPublic ? (
          <GlobeIcon size={15} />
        ) : (
          <LockIcon size={15} />
        )}
        <span>{t(goPublic ? 'tgStartPublic' : 'tgStartPrivate')}</span>
      </button>

      <div className="tg-divider">
        <span className="tg-divider__line" />
        <span className="tg-divider__text">{t('tgOrJoin')}</span>
        <span className="tg-divider__line" />
      </div>

      <div className="tg-join-row">
        <CodeInput
          value={code}
          onChange={(next) => {
            setCode(next);
            setLocalError(null);
          }}
          onPasteText={onPasteText}
          onSubmit={joinRoom}
          disabled={busy !== null}
          invalid={errorText !== null && busy === null}
        />
        <button
          type="button"
          title={t('tgJoin')}
          aria-label={t('tgJoin')}
          disabled={code.length !== CODE_LENGTH || busy !== null}
          onClick={joinRoom}
          className="tg-join-btn"
        >
          {busy === 'join' ? (
            <LoaderIcon size={16} className="tg-spin" />
          ) : (
            <ArrowRightIcon size={16} />
          )}
        </button>
      </div>

      <p className={errorText ? 'tg-footnote is-error' : 'tg-footnote'}>
        {errorText ?? t('tgFootnote')}
      </p>

      {openAvailable && (
        <button
          type="button"
          className="tg-open-entry"
          onClick={() => void rpc('ui.together_set_view', { view: 'open_rooms' }).catch(() => {})}
        >
          <span className="tg-open-entry__icon">
            <GlobeIcon size={15} />
          </span>
          <span className="tg-open-entry__label">{t('tgOpenTitle')}</span>
          {openCount > 0 && <span className="tg-open-entry__count">{openCount}</span>}
          <span className="tg-open-entry__chev">
            <ChevronRightIcon size={14} />
          </span>
        </button>
      )}
    </div>
  );
});
