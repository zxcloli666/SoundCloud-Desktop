import { type KeyboardEvent, memo, useCallback, useEffect, useId, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { ClusterId } from '../core/gen/rpc';
import { useT } from '../i18n';
import { openLayoutContextMenu } from '../player/LayoutContextMenu';
import { useChipScroller } from '../ui/chipStrip';
import { CloseIcon, RefreshIcon, SlidersIcon } from '../ui/Icons';
import {
  isDraftDefault,
  openWaveConstructor,
  resolvePresetTitle,
  useWaveSettingsSlice,
} from './cosmos';
import { StationList } from './StationList';
import './WavePane.css';

export { StationList };

export type WaveTabSpec = {
  id: string;
  label: string;
  pick: () => void;
};

type WaveTabsProps = {
  heads: ReadonlyArray<WaveTabSpec>;
  stations: ReadonlyArray<WaveTabSpec>;
  value: string;
  panelId: string;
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

export const WaveTabs = memo(function WaveTabs(props: WaveTabsProps) {
  const fetching = useSlice('ui.home_wave', (w) => Boolean(w?.fetching || w?.loading));
  const stationActive = props.value === 'wave' || props.stations.some((s) => s.id === props.value);
  const failed = useSlice('ui.home_wave', (w) => w?.trouble === 'error' && w.rows.length > 0);
  const { draft, presets } = useWaveSettingsSlice();
  const [dismissedFor, setDismissedFor] = useState<string | null>(null);
  const t = useT();

  const tuned = !isDraftDefault(draft);
  const presetLabel = resolvePresetTitle(draft.active_preset, presets, t);
  const tuneLabel = presetLabel ?? t('waveTune');

  useEffect(() => {
    if (fetching || !failed) setDismissedFor(null);
  }, [fetching, failed]);

  const dismissed = dismissedFor === props.value;

  const refresh = () => {
    setDismissedFor(null);
    void rpc('ui.home_refresh_station', { station: props.value as ClusterId }).catch(() => {});
  };

  return (
    <>
      <div className="wv-heading">
        <StationTabs {...props} />
        {stationActive && (
          <div className="wv-actions">
            <button
              type="button"
              data-ui="wave-tune"
              className={tuned ? 'wv-tune is-tuned' : 'wv-tune'}
              title={t('waveTuneBtn')}
              aria-label={t('waveTuneBtn')}
              onClick={openWaveConstructor}
            >
              <SlidersIcon size={13} />
              <span className="wv-tune__label">{tuneLabel}</span>
              {tuned && <span className="wv-tune__dot" aria-hidden="true" />}
            </button>
            <button
              type="button"
              className="wv-refresh"
              disabled={fetching}
              aria-busy={fetching}
              title={t('homeRefresh')}
              aria-label={t('homeRefresh')}
              onClick={refresh}
            >
              <RefreshIcon size={14} />
              <span>{t('homeRefresh')}</span>
            </button>
          </div>
        )}
      </div>
      {stationActive && failed && !fetching && !dismissed && (
        <div role="status" data-ui="wave-refresh-error" className="wv-refresh-error">
          <span className="wv-refresh-error__text">{t('homeRefreshError')}</span>
          <button type="button" className="wv-refresh-error__retry" onClick={refresh}>
            {t('retry')}
          </button>
          <button
            type="button"
            className="wv-refresh-error__dismiss"
            aria-label={t('close')}
            onClick={() => setDismissedFor(props.value)}
          >
            <CloseIcon size={11} />
          </button>
        </div>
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

export const WavePane = memo(function WavePane() {
  const t = useT();
  const panelId = useId();
  const activeStation = useSlice('ui.home_wave', (w) => w?.active ?? 'wave');

  useEffect(() => {
    if (activeStation !== 'wave') {
      void rpc('library.home_station', { station: 'wave' }).catch(() => {});
    }
  }, [activeStation]);

  const pickWave = useCallback(() => {
    void rpc('library.home_station', { station: 'wave' }).catch(() => {});
  }, []);

  const waveTab: WaveTabSpec = {
    id: 'wave',
    label: t('homeWaveTitle'),
    pick: pickWave,
  };

  return (
    <section data-ui="wave-pane" aria-label={t('homeWaveTitle')} className="wv-pane__box">
      <WaveTabs heads={[waveTab]} stations={[]} value="wave" panelId={panelId} />
      <div id={panelId}>
        <StationList />
      </div>
    </section>
  );
});
