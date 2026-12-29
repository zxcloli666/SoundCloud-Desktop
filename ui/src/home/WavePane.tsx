import { type KeyboardEvent, memo, useCallback, useId, useRef } from 'react';
import { rpc, useSlice } from '../core';
import type { ClusterId, HomeWaveRow } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { openLayoutContextMenu } from '../player/LayoutContextMenu';
import { useChipScroller } from '../ui/chipStrip';
import { RefreshIcon } from '../ui/Icons';
import { DEFAULT_STATIONS, StationTrackRow, stationLabelKey } from './StationRow';
import './WavePane.css';

const SKELETON_ROWS = [0, 1, 2, 3, 4];
const EMPTY_ROWS: HomeWaveRow[] = [];

export type WaveTabSpec = {
  id: string;
  label: string;
  pick: () => void;
};

function walkTabs(event: KeyboardEvent<HTMLElement>) {
  const tabs = Array.from(event.currentTarget.querySelectorAll<HTMLElement>('[role="tab"]'));
  const at = tabs.indexOf(event.target as HTMLElement);
  const steps: Record<string, number> = {
    ArrowLeft: at - 1,
    ArrowRight: at + 1,
    Home: 0,
    End: tabs.length - 1,
  };
  const to = steps[event.key];
  if (at < 0 || to === undefined) return;
  event.preventDefault();
  event.stopPropagation();
  const next = tabs[(to + tabs.length) % tabs.length];
  if (!next) return;
  next.focus({ preventScroll: true });
  next.click();
}

function openStationsMenu(event: React.MouseEvent) {
  openLayoutContextMenu('stations', event);
}

type WaveTabsProps = {
  heads: ReadonlyArray<WaveTabSpec>;
  stations: ReadonlyArray<WaveTabSpec>;
  value: string;
  panelId: string;
};

export const WaveTabs = memo(function WaveTabs(props: WaveTabsProps) {
  const fetching = useSlice('ui.home_wave', (w) => Boolean(w?.fetching || w?.loading));
  const stationActive = props.value === 'wave' || props.stations.some((s) => s.id === props.value);
  const failed = useSlice('ui.home_wave', (w) => w?.trouble === 'error' && w.rows.length > 0);
  const t = useT();
  return (
    <>
      <div className="wv-heading">
        <StationTabs {...props} />
        {stationActive && (
          <button
            type="button"
            className="wv-refresh"
            disabled={fetching}
            aria-busy={fetching}
            title={t('homeRefresh')}
            aria-label={t('homeRefresh')}
            onClick={() =>
              void rpc('ui.home_refresh_station', { station: props.value as ClusterId }).catch(
                () => {},
              )
            }
          >
            <RefreshIcon size={14} />
            <span>{t('homeRefresh')}</span>
          </button>
        )}
      </div>
      {stationActive && failed && !fetching && (
        <span role="status" className="wv-refresh-error">
          {t('homeRefreshError')}
        </span>
      )}
    </>
  );
});

function StationTabs({ heads, stations, value, panelId }: WaveTabsProps) {
  const t = useT();
  const tabsRef = useRef<HTMLDivElement | null>(null);
  const stripRef = useRef<HTMLDivElement | null>(null);
  useChipScroller(stripRef, stations.length > 0, tabsRef);
  const onStation = stations.some((tab) => tab.id === value);

  if (heads.length + stations.length === 1) {
    return (
      <h2 onContextMenu={openStationsMenu} className="wv-head">
        {heads[0]?.label}
      </h2>
    );
  }

  return (
    <div
      ref={tabsRef}
      role="tablist"
      data-ui="wave-tabs"
      aria-label={t('homeWaveTitle')}
      onKeyDown={walkTabs}
      onContextMenu={openStationsMenu}
      className="wv-tabs"
    >
      {heads.map((tab) => {
        const selected = tab.id === value;
        return (
          <button
            key={tab.id}
            type="button"
            role="tab"
            data-ui="wave-tab"
            aria-selected={selected}
            aria-controls={panelId}
            tabIndex={selected ? 0 : -1}
            onClick={tab.pick}
            className={
              selected
                ? 'wv-tab wv-tab--head is-selected'
                : onStation && tab.id === 'wave'
                  ? 'wv-tab wv-tab--head is-parent'
                  : 'wv-tab wv-tab--head'
            }
          >
            {tab.label}
          </button>
        );
      })}
      {stations.length > 0 && (
        <div ref={stripRef} role="presentation" className="station-strip wv-strip">
          {stations.map((tab) => {
            const selected = tab.id === value;
            return (
              <button
                key={tab.id}
                type="button"
                role="tab"
                data-ui="wave-tab"
                aria-selected={selected}
                aria-controls={panelId}
                tabIndex={selected ? 0 : -1}
                onClick={tab.pick}
                className={selected ? 'wv-tab wv-tab--sub is-selected' : 'wv-tab wv-tab--sub'}
              >
                {tab.label}
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}

export const StationList = memo(function StationList({ framed = false }: { framed?: boolean }) {
  const t = useT();
  const active = useSlice('ui.home_wave', (w) => w?.active ?? 'wave');
  const rows = useSlice('ui.home_wave', (w) => w?.rows ?? EMPTY_ROWS);
  const trouble = useSlice('ui.home_wave', (w) => w?.trouble ?? null);

  if (rows.length === 0) {
    if (trouble) {
      const titleMap: Record<typeof trouble, MessageKey> = {
        error: active === 'wave' ? 'homeWaveErrorTitle' : 'homeRefreshError',
        all_liked: 'homeWaveAllLikedTitle',
        building: 'homeWaveBuildingTitle',
        cold: 'homeWaveColdTitle',
      };
      const descMap: Record<typeof trouble, MessageKey> = {
        error: 'homeWaveErrorDesc',
        all_liked: 'homeWaveAllLikedDesc',
        building: 'homeWaveBuildingDesc',
        cold: 'homeWaveColdDesc',
      };
      return (
        <div data-ui="wave-trouble" className="wv-trouble">
          <p className="wv-trouble__title">{t(titleMap[trouble])}</p>
          <p className="wv-trouble__desc">{t(descMap[trouble])}</p>
          {trouble === 'error' && (
            <button
              type="button"
              onClick={() =>
                void rpc('ui.home_refresh_station', { station: active }).catch(() => {})
              }
              className="wv-trouble__retry"
            >
              {t('retry')}
            </button>
          )}
        </div>
      );
    }
    return (
      <div aria-busy="true" className="wv-list">
        {SKELETON_ROWS.map((idx) => (
          <span key={idx} className="wv-skel" />
        ))}
      </div>
    );
  }

  return (
    <ul className={rows.length > 5 ? 'wv-list is-scroll' : 'wv-list'}>
      {rows.map((row) => (
        <StationTrackRow
          key={row.artist_id ? `${row.artist_id}:${row.urn}` : row.urn}
          station={active}
          row={row}
          framed={framed}
        />
      ))}
    </ul>
  );
});

export const WavePane = memo(function WavePane() {
  const t = useT();
  const panelId = useId();
  const stations = useSlice('ui.home_wave', (w) => w?.stations ?? DEFAULT_STATIONS);
  const active = useSlice('ui.home_wave', (w) => w?.active ?? 'wave');

  const pick = useCallback((station: ClusterId) => {
    void rpc('library.home_station', { station }).catch(() => {});
  }, []);

  const waveTab: WaveTabSpec = {
    id: 'wave',
    label: t('homeWaveTitle'),
    pick: () => pick('wave'),
  };
  const stationTabs: WaveTabSpec[] = stations
    .filter((id) => id !== 'wave')
    .map((id) => ({
      id,
      label: t(stationLabelKey(id)),
      pick: () => pick(id),
    }));

  return (
    <section data-ui="wave-pane" aria-label={t('homeWaveTitle')} className="wv-pane__box">
      <WaveTabs heads={[waveTab]} stations={stationTabs} value={active} panelId={panelId} />
      <div id={panelId} role={stationTabs.length > 0 ? 'tabpanel' : undefined}>
        <StationList />
      </div>
    </section>
  );
});
