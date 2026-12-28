import { memo, useCallback, useId } from 'react';
import { rpc, useSlice } from '../core';
import type { ClusterId, HomeUpNextItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { openTrackMenu } from '../menu';
import { navigate } from '../router';
import { formatTime, imageProxyUrl, TrackRating, TrackRow, VirtualList } from '../ui';
import { DEFAULT_STATIONS, stationLabelKey } from './StationRow';
import { StationList, type WaveTabSpec, WaveTabs } from './WavePane';

const EMPTY_ITEMS: HomeUpNextItem[] = [];

const UpNextRow = memo(function UpNextRow({
  item,
  asListItem = true,
}: {
  item: HomeUpNextItem;
  asListItem?: boolean;
}) {
  const cover = imageProxyUrl(item.cover_raw, 't200x200');
  const duration = item.duration_ms > 0 ? formatTime(item.duration_ms / 1000) : '';

  const onPlay = useCallback(() => {
    void rpc('player.play_index', { index: item.queue_index }).catch(() => {});
  }, [item.queue_index]);

  const onOpenArtist = useCallback(() => {
    if (item.artist_route) navigate(item.artist_route);
  }, [item.artist_route]);

  const row = (
    <TrackRow
      dataUi="up-next-row"
      urn={item.urn}
      cover={cover}
      title={item.title}
      subtitle={item.artist}
      duration={duration}
      framed
      badge={<TrackRating rating={item.rating} hasVideo={item.has_video} />}
      onPlay={onPlay}
      onSubtitleClick={item.artist_route ? onOpenArtist : undefined}
      onContextMenu={(e) =>
        openTrackMenu(e, { urn: item.urn, surface: 'queue', queueIndex: item.queue_index })
      }
    />
  );

  return asListItem ? <li className="wv-item">{row}</li> : row;
});

export const DeckAside = memo(function DeckAside({ idle }: { idle: boolean }) {
  const t = useT();
  const panelId = useId();
  const items = useSlice('ui.home_up_next', (u) => u?.items ?? EMPTY_ITEMS);
  const stations = useSlice('ui.home_wave', (w) => w?.stations ?? DEFAULT_STATIONS);
  const active = useSlice('ui.home_wave', (w) => w?.active ?? 'wave');
  const savedAside = useSlice('settings.desktop', (s) => s?.home_aside ?? 'next');

  const pickStation = useCallback((station: ClusterId) => {
    void rpc('settings.desktop_patch', { home_aside: 'wave' }).catch(() => {});
    void rpc('library.home_station', { station }).catch(() => {});
  }, []);

  const queued = !idle && items.length > 0;
  const onNext = queued && savedAside === 'next';

  const nextTab: WaveTabSpec = {
    id: 'next',
    label: t('homeUpNext'),
    pick: () => void rpc('settings.desktop_patch', { home_aside: 'next' }).catch(() => {}),
  };
  const waveTab: WaveTabSpec = {
    id: 'wave',
    label: t('homeWaveTitle'),
    pick: () => pickStation('wave'),
  };
  const stationTabs: WaveTabSpec[] = stations
    .filter((id) => id !== 'wave')
    .map((id) => ({
      id,
      label: t(stationLabelKey(id)),
      pick: () => pickStation(id),
    }));

  const getKey = useCallback((item: HomeUpNextItem) => `${item.queue_index}:${item.urn}`, []);
  const renderRow = useCallback(
    (item: HomeUpNextItem) => <UpNextRow item={item} asListItem={false} />,
    [],
  );

  return (
    <div className={idle ? 'dk-aside-stack is-narrow-only' : 'dk-aside-stack'}>
      <div className="dk-narrow-only">
        <WaveTabs
          heads={queued ? [nextTab, waveTab] : [waveTab]}
          stations={stationTabs}
          value={onNext ? 'next' : active}
          panelId={panelId}
        />
      </div>
      {!onNext && (
        <div id={panelId} role="tabpanel" className="dk-narrow-only">
          <StationList framed />
        </div>
      )}
      {!idle && (
        <section
          id={onNext ? panelId : undefined}
          data-ui="up-next"
          aria-label={t('homeUpNext')}
          className={onNext ? 'dk-upnext is-narrow-on' : 'dk-upnext'}
        >
          <h2 className="dk-upnext__title">{t('homeUpNext')}</h2>
          {items.length > 6 ? (
            <VirtualList
              items={items}
              rowHeight={66}
              gap={9}
              overscan={2}
              initialCount={7}
              getKey={getKey}
              renderRow={renderRow}
              className="dk-upnext__list is-scroll"
            />
          ) : (
            <ul className={items.length > 3 ? 'dk-upnext__list is-scroll' : 'dk-upnext__list'}>
              {items.map((item) => (
                <UpNextRow key={`${item.queue_index}:${item.urn}`} item={item} />
              ))}
              {items.length === 0 && <li className="dk-upnext__empty">{t('homeEmptyQueue')}</li>}
            </ul>
          )}
        </section>
      )}
    </div>
  );
});
