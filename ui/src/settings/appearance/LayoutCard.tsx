import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type {
  LayoutItemView,
  LayoutResetGroup,
  LayoutScope,
  PlayerSeekStyle,
} from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { EyeIcon, EyeOffIcon, LayoutGridIcon, LockIcon, RotateCcwIcon } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';
import { LayoutList, RowIconButton } from './LayoutList';
import { layoutItemMeta } from './layoutItems';
import { PinnedEditor } from './PinnedEditor';
import { PlacementEditor, type PlayerSurface } from './PlacementEditor';

type MainTab = 'sidebar' | 'library' | 'home' | 'player';

const TABS: ReadonlyArray<{ id: MainTab; labelKey: MessageKey }> = [
  { id: 'sidebar', labelKey: 'stLayoutSidebar' },
  { id: 'library', labelKey: 'stLayoutLibrary' },
  { id: 'home', labelKey: 'stLayoutHome' },
  { id: 'player', labelKey: 'stLayoutPlayer' },
];

const HINTS: Record<MainTab, MessageKey> = {
  sidebar: 'apLayoutSidebarHint',
  library: 'apLayoutPageHint',
  home: 'apLayoutPageHint',
  player: 'apLayoutPlayerHint',
};

const BlocksEditor = memo(function BlocksEditor({
  scope,
  entries,
}: {
  scope: Exclude<LayoutScope, 'player' | 'deck'>;
  entries: readonly LayoutItemView[];
}) {
  const t = useT();
  const items = entries.map((entry) => {
    const meta = layoutItemMeta(scope, entry.id);
    const offlineHint = scope === 'sidebar' && entry.id === 'offline' && entry.hidden;
    return {
      id: entry.id,
      icon: meta.icon,
      label: t(meta.label),
      hint: offlineHint ? t('apLayoutOfflineAuto') : undefined,
      dimmed: entry.hidden,
      fixed: entry.fixed,
      trailing: entry.locked ? (
        <span
          className="ap-list-btn"
          title={t('apLayoutAlwaysVisible')}
          aria-label={t('apLayoutAlwaysVisible')}
        >
          <LockIcon size={14} />
        </span>
      ) : (
        <RowIconButton
          label={entry.hidden ? t('apLayoutShow') : t('apLayoutHide')}
          active={!entry.hidden}
          onClick={() =>
            void rpc('ui.appearance_layout_toggle', { scope, id: entry.id }).catch(() => {})
          }
        >
          {entry.hidden ? <EyeOffIcon size={15} /> : <EyeIcon size={15} />}
        </RowIconButton>
      ),
    };
  });

  return (
    <LayoutList
      items={items}
      onMove={(from, to) =>
        void rpc('ui.appearance_layout_move', { scope, from, to }).catch(() => {})
      }
    />
  );
});

export const LayoutCard = memo(function LayoutCard() {
  const t = useT();
  const [tab, setTab] = useState<MainTab>('sidebar');
  const [surface, setSurface] = useState<PlayerSurface>('player');
  const layouts = useSlice('ui.layouts', (v) => v);
  const seekStyle = useSlice('settings.desktop', (s) => s?.player_seek_style ?? 'waveform');

  const resetGroup: LayoutResetGroup = tab === 'player' ? surface : tab;
  const pristine = (() => {
    if (!layouts) return true;
    if (resetGroup === 'sidebar') return layouts.sidebar_default;
    if (resetGroup === 'library') return layouts.library_default;
    if (resetGroup === 'home') return layouts.home_default;
    if (resetGroup === 'player') return layouts.player_default;
    return layouts.deck_default;
  })();

  const entriesOf = (scope: Exclude<LayoutScope, 'player' | 'deck'>) => layouts?.[scope] ?? [];

  return (
    <SettingsCard
      title={t('stLayoutTitle')}
      desc={t('stLayoutDesc')}
      icon={<LayoutGridIcon size={17} />}
      action={
        <SettingsButton
          tone="quiet"
          disabled={pristine}
          icon={<RotateCcwIcon size={13} />}
          label={t('stLayoutReset')}
          onClick={() =>
            void rpc('ui.appearance_layout_reset_group', { group: resetGroup }).catch(() => {})
          }
        />
      }
    >
      <SettingsBlock className="ap-stack">
        <SettingsSegmented
          value={tab}
          onChange={setTab}
          full
          options={TABS.map((item) => ({ id: item.id, label: t(item.labelKey) }))}
        />
        <p className="set-muted">{t(HINTS[tab])}</p>
        {tab !== 'player' && <BlocksEditor scope={tab} entries={entriesOf(tab)} />}
      </SettingsBlock>

      {tab === 'player' && (
        <>
          <PlacementEditor surface={surface} onSurface={setSurface} />
          <SettingsRow
            title="Полоса перемотки плеера"
            desc="Волна трека по умолчанию или простая полоса как в v8"
          >
            <SettingsSegmented<PlayerSeekStyle>
              value={seekStyle}
              options={[
                { id: 'waveform', label: 'Волна' },
                { id: 'bar', label: 'Полоса' },
              ]}
              onChange={(next) =>
                void rpc('settings.desktop_patch', { player_seek_style: next }).catch(() => {})
              }
            />
          </SettingsRow>
        </>
      )}

      {tab === 'sidebar' && (
        <>
          <div data-ui="settings-row" className="set-row ap-stack" style={{ padding: '12px 0' }}>
            <div className="ap-subhead">{t('sidebarQuickAccess')}</div>
            <BlocksEditor scope="quick" entries={entriesOf('quick')} />
          </div>
          <PinnedEditor />
        </>
      )}

      {tab === 'home' && (
        <div data-ui="settings-row" className="set-row ap-stack" style={{ padding: '12px 0' }}>
          <div className="ap-subhead">{t('apLayoutStations')}</div>
          <BlocksEditor scope="stations" entries={entriesOf('stations')} />
        </div>
      )}
    </SettingsCard>
  );
});
