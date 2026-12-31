import { memo } from 'react';
import { rpc, useMobileUi, useSlice } from '../core';
import type { HomeWaveRow } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { StationTrackRow } from './StationRow';

const SKELETON_ROWS = [0, 1, 2, 3, 4];
const EMPTY_ROWS: HomeWaveRow[] = [];

export const StationList = memo(function StationList({ framed = false }: { framed?: boolean }) {
  const t = useT();
  const mobile = useMobileUi();
  const active = useSlice('ui.home_wave', (w) => w?.active ?? 'wave');
  const allRows = useSlice('ui.home_wave', (w) => w?.rows ?? EMPTY_ROWS);
  const rows = mobile ? allRows.slice(0, 6) : allRows;
  const trouble = useSlice('ui.home_wave', (w) => w?.trouble ?? null);
  const loading = useSlice('ui.home_wave', (w) => w?.loading ?? true);
  const fetching = useSlice('ui.home_wave', (w) => Boolean(w?.fetching || w?.loading));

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
              disabled={fetching}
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
    if (loading) {
      return (
        <div aria-busy="true" className="wv-list">
          {SKELETON_ROWS.map((idx) => (
            <span key={idx} className="wv-skel" />
          ))}
        </div>
      );
    }
    return (
      <div data-ui="wave-empty" className="wv-trouble">
        <p className="wv-trouble__title">{t('homeStationEmpty')}</p>
        <button
          type="button"
          disabled={fetching}
          onClick={() => void rpc('ui.home_refresh_station', { station: active }).catch(() => {})}
          className="wv-trouble__retry"
        >
          {t('homeRefresh')}
        </button>
      </div>
    );
  }

  return (
    <ul className={!mobile && rows.length > 5 ? 'wv-list is-scroll' : 'wv-list'}>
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
