import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { LayoutEntry, LayoutScope, PinnedPlaylist, Zone } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CloseIcon, SlidersIcon, Switch } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';

type TabScope = 'sidebar' | 'library' | 'home' | 'player';

const SCOPE_ITEMS: Record<Exclude<LayoutScope, 'player' | 'deck'>, readonly string[]> = {
  sidebar: ['home', 'moments', 'search', 'library', 'discover', 'offline', 'chats'],
  quick: ['history', 'likes', 'superlikes', 'playlists', 'following', 'stats'],
  library: [
    'continue',
    'fresh',
    'likes',
    'superlikes',
    'playlists',
    'following',
    'history',
    'dislikes',
    'local',
    'stats',
  ],
  home: ['river', 'moments', 'releases', 'shelf', 'archive'],
  stations: ['wave', 'discover', 'familiar', 'chill', 'energy'],
};

const PLAYER_BUTTONS = [
  'like',
  'dislike',
  'playlist',
  'sound',
  'lyrics',
  'queue',
  'shuffle',
  'repeat',
  'together',
  'mic',
  'volume',
] as const;

const ZONES: ReadonlyArray<Zone> = ['left', 'before', 'after', 'right'];
const EMPTY_PINS: PinnedPlaylist[] = [];

function normalizeEntries(
  raw: LayoutEntry[] | undefined,
  defaults: readonly string[],
): LayoutEntry[] {
  if (raw && raw.length > 0) return raw;
  return defaults.map((id) => ({ id, hidden: false }));
}

const OrderList = memo(function OrderList({
  scope,
  title,
}: {
  scope: Exclude<LayoutScope, 'player' | 'deck'>;
  title: string;
}) {
  const raw = useSlice('settings.desktop', (s) => s?.layouts[scope]);
  const entries = normalizeEntries(raw, SCOPE_ITEMS[scope]);

  const save = (next: LayoutEntry[]) => {
    void rpc('settings.desktop_set_layout', { scope, entries: next }).catch(() => {});
  };

  const move = (idx: number, dir: -1 | 1) => {
    const target = idx + dir;
    if (target < 0 || target >= entries.length) return;
    const next = [...entries];
    const [item] = next.splice(idx, 1);
    if (item) next.splice(target, 0, item);
    save(next);
  };

  const toggle = (id: string) => {
    save(entries.map((e) => (e.id === id ? { ...e, hidden: !e.hidden } : e)));
  };

  return (
    <SettingsRow title={title} stacked>
      <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
        {entries.map((entry, idx) => (
          <div
            key={entry.id}
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              padding: '6px 10px',
              borderRadius: 10,
              background: 'var(--set-well)',
              fontSize: 12.5,
            }}
          >
            <span>{entry.id}</span>
            <div className="set-inline-row" style={{ gap: 6 }}>
              <button
                type="button"
                className="sound-mini-btn"
                disabled={idx === 0}
                onClick={() => move(idx, -1)}
              >
                ↑
              </button>
              <button
                type="button"
                className="sound-mini-btn"
                disabled={idx === entries.length - 1}
                onClick={() => move(idx, 1)}
              >
                ↓
              </button>
              <Switch checked={!entry.hidden} onChange={() => toggle(entry.id)} label={entry.id} />
            </div>
          </div>
        ))}
      </div>
    </SettingsRow>
  );
});

const PinnedEditor = memo(function PinnedEditor() {
  const pins = useSlice('settings.desktop', (s) => s?.pinnedPlaylists ?? EMPTY_PINS);
  if (pins.length === 0) return null;

  return (
    <SettingsRow title="Pinned playlists" stacked>
      <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
        {pins.map((pl) => (
          <div
            key={pl.urn}
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              padding: '6px 10px',
              borderRadius: 10,
              background: 'var(--set-well)',
              fontSize: 12.5,
            }}
          >
            <span className="set-truncate">{pl.title}</span>
            <button
              type="button"
              className="set-btn"
              data-tone="erase"
              onClick={() =>
                void rpc('settings.desktop_unpin_playlist', { urn: pl.urn }).catch(() => {})
              }
            >
              <CloseIcon size={12} />
            </button>
          </div>
        ))}
      </div>
    </SettingsRow>
  );
});

const PlayerZonesEditor = memo(function PlayerZonesEditor() {
  const t = useT();
  const [surface, setSurface] = useState<'player' | 'deck'>('player');
  const raw = useSlice('settings.desktop', (s) => s?.layouts[surface]);
  const entries = normalizeEntries(raw, PLAYER_BUTTONS);

  const save = (next: LayoutEntry[]) => {
    void rpc('settings.desktop_set_layout', { scope: surface, entries: next }).catch(() => {});
  };

  const assignZone = (btn: string, zone: Zone) => {
    save(entries.map((e) => (e.id === btn ? { ...e, zone } : e)));
  };

  const toggleBtn = (btn: string) => {
    save(entries.map((e) => (e.id === btn ? { ...e, hidden: !e.hidden } : e)));
  };

  return (
    <SettingsBlock>
      <div style={{ marginBottom: 10 }}>
        <SettingsSegmented
          value={surface}
          options={[
            { id: 'player', label: t('stLayoutPlayer') },
            { id: 'deck', label: t('stLayoutDeck') },
          ]}
          onChange={setSurface}
        />
      </div>
      <div
        data-ui="player-zones"
        data-surface={surface}
        style={{ display: 'flex', flexDirection: 'column', gap: 6 }}
      >
        {entries.map((entry) => (
          <div
            key={entry.id}
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              gap: 8,
              padding: '6px 10px',
              borderRadius: 10,
              background: 'var(--set-well)',
              fontSize: 12.5,
            }}
          >
            <span>{entry.id}</span>
            <div className="set-inline-row" style={{ gap: 6 }}>
              {ZONES.map((z) => (
                <button
                  key={z}
                  type="button"
                  data-zone={z}
                  className="sound-mini-btn"
                  data-active={(entry.zone ?? 'right') === z ? 'true' : 'false'}
                  onClick={() => assignZone(entry.id, z)}
                >
                  {z}
                </button>
              ))}
              <Switch
                checked={!entry.hidden}
                onChange={() => toggleBtn(entry.id)}
                label={entry.id}
              />
            </div>
          </div>
        ))}
      </div>
    </SettingsBlock>
  );
});

export const LayoutCard = memo(function LayoutCard() {
  const t = useT();
  const [tab, setTab] = useState<TabScope>('sidebar');

  return (
    <SettingsCard
      title={t('stLayoutTitle')}
      desc={t('stLayoutDesc')}
      icon={<SlidersIcon size={17} />}
      action={
        <SettingsButton
          tone="quiet"
          label={t('stLayoutReset')}
          onClick={() => void rpc('settings.desktop_reset_layout', { scope: tab }).catch(() => {})}
        />
      }
    >
      <SettingsBlock>
        <SettingsSegmented<TabScope>
          value={tab}
          full
          options={[
            { id: 'sidebar', label: t('stLayoutSidebar'), holds: ['sidebar', 'pinned'] },
            { id: 'library', label: t('stLayoutLibrary'), holds: ['library'] },
            { id: 'home', label: t('stLayoutHome'), holds: ['home', 'stations'] },
            { id: 'player', label: t('stLayoutPlayer'), holds: ['player', 'deck'] },
          ]}
          onChange={setTab}
        />
      </SettingsBlock>

      {tab === 'sidebar' && (
        <>
          <OrderList scope="sidebar" title={t('stLayoutSidebar')} />
          <OrderList scope="quick" title="Quick access" />
          <PinnedEditor />
        </>
      )}
      {tab === 'library' && <OrderList scope="library" title={t('stLayoutLibrary')} />}
      {tab === 'home' && (
        <>
          <OrderList scope="home" title={t('stLayoutHome')} />
          <OrderList scope="stations" title="Stations" />
        </>
      )}
      {tab === 'player' && <PlayerZonesEditor />}
    </SettingsCard>
  );
});
