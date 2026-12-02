import { memo } from 'react';
import { rpc, useConnectionStatus, useSlice } from '../core';
import type { PlaybackQuality } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CloseIcon, IconButton, OpenExternalIcon } from '../ui';
import './DeckBezel.css';

type Telemetry = {
  hasTrack: boolean;
  playing: boolean;
  quality: PlaybackQuality | null;
  rate: number;
  hasAb: boolean;
};

function sameTelemetry(a: Telemetry, b: Telemetry): boolean {
  return (
    a.hasTrack === b.hasTrack &&
    a.playing === b.playing &&
    a.quality === b.quality &&
    a.rate === b.rate &&
    a.hasAb === b.hasAb
  );
}

export const DeckBezel = memo(function DeckBezel() {
  const t = useT();
  const connection = useConnectionStatus();
  const offline = useSlice('api.hosts', (h) => h?.offline ?? false);
  const loading = useSlice('player.deck', (d) => d?.loading ?? false);
  const info = useSlice(
    'player.now',
    (now): Telemetry => ({
      hasTrack: now?.track !== null && now?.track !== undefined,
      playing: now?.playing ?? false,
      quality: now?.quality ?? null,
      rate: now?.rate ?? 1,
      hasAb: now?.abLoop !== null && now?.abLoop !== undefined,
    }),
    sameTelemetry,
  );

  const disconnected = connection === 'disconnected';
  const ledClass =
    disconnected || offline
      ? 'dk-led is-bad'
      : loading
        ? 'dk-led is-load'
        : info.playing && info.hasTrack
          ? 'dk-led is-live'
          : 'dk-led';

  const qualityLabel = info.quality ? info.quality.toUpperCase() : null;
  const showRate = info.hasTrack && Math.abs(info.rate - 1) > 0.01;
  const rateLabel = `${Number(info.rate.toFixed(2))}x`;

  return (
    <div className="dk-bezel" data-ui="tray-bezel" data-drag-region="1">
      <div className="dk-telemetry">
        <span className={ledClass} aria-hidden="true" />
        {disconnected || offline ? (
          <span className="dk-chip is-bad">{t('offline')}</span>
        ) : (
          <>
            {qualityLabel && (
              <span className={info.quality === 'sq' ? 'dk-chip' : 'dk-chip is-accent'}>
                {qualityLabel}
              </span>
            )}
            {showRate && <span className="dk-chip">{rateLabel}</span>}
            {info.hasAb && <span className="dk-chip is-accent">A-B</span>}
          </>
        )}
      </div>

      <div className="dk-grip" data-drag-region="1" aria-hidden="true">
        <i />
        <i />
        <i />
      </div>

      <div className="dk-win-keys">
        <IconButton
          variant="ghost"
          size="xs"
          aria-label={t('openApp')}
          title={t('openApp')}
          icon={<OpenExternalIcon size={12} />}
          onClick={() => void rpc('tray.show_window').catch(() => {})}
        />
        <IconButton
          variant="ghost"
          size="xs"
          aria-label={t('close')}
          title={t('close')}
          icon={<CloseIcon size={10} />}
          onClick={() => void rpc('tray.hide_popover').catch(() => {})}
        />
      </div>
    </div>
  );
});
