import { memo, useCallback, useState } from 'react';
import { RpcFailure, rpc, useSlice } from '../core';
import type { TogetherOpenRoomItem } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import {
  ChevronLeftIcon,
  LoaderIcon,
  PlusIcon,
  RadioIcon,
  RefreshIcon,
  SearchIcon,
  VirtualList,
} from '../ui';
import { roomErrorKey } from './errors';
import { OpenRoomRow } from './OpenRoomRow';

const SKELETON_ROWS = [0, 1, 2];
const EMPTY_ROOMS: ReadonlyArray<TogetherOpenRoomItem> = [];

const OpenRoomsHeader = memo(function OpenRoomsHeader({
  creating,
  createDisabled,
  onCreate,
}: {
  creating: boolean;
  createDisabled: boolean;
  onCreate: () => void;
}) {
  const t = useT();
  const loading = useSlice('ui.together_open', (s) => s?.loading ?? false);
  const query = useSlice('ui.together_open', (s) => s?.query ?? '');
  const [draft, setDraft] = useState(query);
  const hideFull = useSlice('ui.together_open', (s) => s?.hide_full ?? false);
  const totalCount = useSlice('ui.together_open', (s) => s?.total_count ?? 0);

  const refresh = useCallback(() => {
    void rpc('rooms.open_list').catch(() => {});
  }, []);

  const onQuery = useCallback((value: string) => {
    setDraft(value);
    void rpc('ui.together_set_open_filter', { query: value, hide_full: null }).catch(() => {});
  }, []);

  const showFilter = totalCount > 4 || draft.length > 0 || hideFull;

  return (
    <>
      <div className="tg-open__head">
        <button
          type="button"
          title={t('tgOpenBack')}
          aria-label={t('tgOpenBack')}
          data-ui="back"
          className="tg-icon-btn"
          onClick={() => void rpc('ui.together_set_view', { view: 'start' }).catch(() => {})}
        >
          <ChevronLeftIcon size={16} />
        </button>
        <p className="tg-open__title">{t('tgOpenTitle')}</p>
        <button
          type="button"
          disabled={creating || createDisabled}
          className="tg-open__create"
          onClick={onCreate}
        >
          {creating ? <LoaderIcon size={12} className="tg-spin" /> : <PlusIcon size={12} />}
          <span>{t('tgOpenCreate')}</span>
        </button>
        <button
          type="button"
          title={t('tgOpenRefresh')}
          aria-label={t('tgOpenRefresh')}
          disabled={loading}
          className="tg-icon-btn"
          onClick={refresh}
        >
          <span className={loading ? 'tg-spin' : undefined}>
            <RefreshIcon size={14} />
          </span>
        </button>
      </div>

      {showFilter && (
        <div className="tg-open__filter">
          <div className="tg-open__search">
            <SearchIcon size={13} />
            <input
              type="text"
              value={draft}
              placeholder={t('tgOpenSearch')}
              aria-label={t('tgOpenSearch')}
              onChange={(e) => onQuery(e.target.value)}
            />
          </div>
          <button
            type="button"
            aria-pressed={hideFull}
            className={hideFull ? 'tg-open__chip is-on' : 'tg-open__chip'}
            onClick={() =>
              void rpc('ui.together_set_open_filter', {
                query: null,
                hide_full: !hideFull,
              }).catch(() => {})
            }
          >
            {t('tgOpenHideFull')}
          </button>
        </div>
      )}
    </>
  );
});

const OpenRoomsWindow = memo(function OpenRoomsWindow({
  items,
  joining,
  disabled,
  onJoin,
}: {
  items: ReadonlyArray<TogetherOpenRoomItem>;
  joining: string | null;
  disabled: boolean;
  onJoin: (hostId: string) => void;
}) {
  const getKey = useCallback((room: TogetherOpenRoomItem) => room.host_id, []);
  const renderRow = useCallback(
    (room: TogetherOpenRoomItem) => (
      <OpenRoomRow
        room={room}
        joining={joining === room.host_id}
        disabled={disabled}
        onJoin={onJoin}
      />
    ),
    [disabled, joining, onJoin],
  );

  return (
    <ProfileScope id="together-open-window">
      <VirtualList
        items={items}
        rowHeight={56}
        gap={4}
        height={300}
        overscan={4}
        className="tg-open__list tg-open__list--virt"
        getKey={getKey}
        renderRow={renderRow}
      />
    </ProfileScope>
  );
});

const OpenRoomsBody = memo(function OpenRoomsBody({
  creating,
  createErr,
  onClearCreateErr,
}: {
  creating: boolean;
  createErr: string | null;
  onClearCreateErr: () => void;
}) {
  const t = useT();
  const connecting = useSlice('ui.together_shell', (s) => s?.connecting ?? false);
  const loaded = useSlice('ui.together_open', (s) => s?.loaded ?? false);
  const loading = useSlice('ui.together_open', (s) => s?.loading ?? false);
  const failed = useSlice('ui.together_open', (s) => s?.failed ?? false);
  const listError = useSlice('ui.together_open', (s) => s?.error ?? null);
  const totalCount = useSlice('ui.together_open', (s) => s?.total_count ?? 0);
  const items = useSlice('ui.together_open', (s) => s?.rooms ?? EMPTY_ROOMS);

  const [joining, setJoining] = useState<string | null>(null);
  const [joinErr, setJoinErr] = useState<string | null>(null);

  const onJoin = useCallback(
    (hostId: string) => {
      setJoining(hostId);
      setJoinErr(null);
      onClearCreateErr();
      void rpc('rooms.join_open', { host_id: hostId })
        .catch((err: unknown) => {
          if (err instanceof RpcFailure && err.message) setJoinErr(err.message);
          else setJoinErr(t('tgErrClosed'));
        })
        .finally(() => setJoining(null));
    },
    [onClearCreateErr, t],
  );

  const errText = createErr ?? joinErr ?? (listError ? t(roomErrorKey(listError, true)) : null);
  const rowDisabled = joining !== null || creating || connecting;

  return (
    <>
      {!loaded && loading && (
        <div className="tg-open__list">
          {SKELETON_ROWS.map((row) => (
            <div key={row} className="tg-open-skel">
              <div className="tg-open-skel__art" />
              <div className="tg-open-skel__lines">
                <div className="tg-open-skel__l1" />
                <div className="tg-open-skel__l2" />
              </div>
            </div>
          ))}
        </div>
      )}

      {!loaded && !loading && failed && (
        <div className="tg-notice">
          <span className="tg-notice__icon">
            <RadioIcon size={18} />
          </span>
          <p className="tg-notice__title">{t('tgOpenFailed')}</p>
        </div>
      )}

      {loaded && items.length === 0 && (
        <div className="tg-notice">
          <span className="tg-notice__icon">
            <RadioIcon size={18} />
          </span>
          <p className="tg-notice__title">
            {totalCount > 0 ? t('tgOpenFilteredEmpty') : t('tgOpenEmpty')}
          </p>
          {totalCount === 0 && <p className="tg-notice__hint">{t('tgOpenEmptyHint')}</p>}
        </div>
      )}

      {items.length > 0 &&
        (items.length > 12 ? (
          <OpenRoomsWindow items={items} joining={joining} disabled={rowDisabled} onJoin={onJoin} />
        ) : (
          <div className="tg-open__list">
            {items.map((room) => (
              <OpenRoomRow
                key={room.host_id}
                room={room}
                joining={joining === room.host_id}
                disabled={rowDisabled}
                onJoin={onJoin}
              />
            ))}
          </div>
        ))}

      {errText && <p className="tg-footnote is-error">{errText}</p>}
    </>
  );
});

export const OpenRooms = memo(function OpenRooms() {
  const t = useT();
  const connecting = useSlice('ui.together_shell', (s) => s?.connecting ?? false);
  const openAvailable = useSlice('ui.together_shell', (s) => s?.open_available ?? true);
  const [creating, setCreating] = useState(false);
  const [createErr, setCreateErr] = useState<string | null>(null);

  const onCreate = useCallback(() => {
    setCreating(true);
    setCreateErr(null);
    void rpc('rooms.clear_error').catch(() => {});
    void rpc('rooms.create', { public: openAvailable, title: null })
      .catch((err: unknown) => {
        if (err instanceof RpcFailure && err.message) setCreateErr(err.message);
        else setCreateErr(t('tgErrGeneric'));
      })
      .finally(() => setCreating(false));
  }, [openAvailable, t]);

  const clearCreateErr = useCallback(() => setCreateErr(null), []);

  return (
    <div className="tg-open">
      <ProfileScope id="together-open-panel">
        <OpenRoomsHeader creating={creating} createDisabled={connecting} onCreate={onCreate} />
      </ProfileScope>
      <OpenRoomsBody creating={creating} createErr={createErr} onClearCreateErr={clearCreateErr} />
    </div>
  );
});
