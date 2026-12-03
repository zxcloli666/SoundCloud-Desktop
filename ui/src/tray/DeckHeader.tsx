import { memo } from 'react';
import { reconnect, rpc, useConnectionStatus, useSlice } from '../core';
import { useT } from '../i18n';
import { Button, resolveTrackDisplay, WaveIcon } from '../ui';
import './DeckHeader.css';

const DeckTrackRow = memo(function DeckTrackRow({
  urn,
  playing,
}: {
  urn: string;
  playing: boolean;
}) {
  const t = useT();
  const track = useSlice(`track:${urn}`, (v) => v);
  const local = useSlice(`local_track:${urn}`, (v) => v);
  const info = resolveTrackDisplay(track, local, urn);

  return (
    <div className="dk-head" data-ui="tray-header">
      <button
        type="button"
        className="dk-art"
        aria-label={t('openApp')}
        onClick={() => void rpc('tray.show_window').catch(() => {})}
      >
        {info.cover ? (
          <img src={info.cover} alt="" width={50} height={50} />
        ) : (
          <span className="dk-art-empty" aria-hidden="true">
            <WaveIcon size={20} />
          </span>
        )}
        <span className={playing ? 'dk-vu is-live' : 'dk-vu is-static'} aria-hidden="true">
          <i />
          <i />
          <i />
        </span>
      </button>
      <div className="dk-meta" key={urn}>
        <div className="dk-title">{info.title}</div>
        <div className="dk-artist">{info.artist || t('appName')}</div>
      </div>
    </div>
  );
});

export const DeckHeader = memo(function DeckHeader() {
  const t = useT();
  const connection = useConnectionStatus();
  const trackUrn = useSlice('player.now', (now) => now?.track ?? null);
  const playing = useSlice('player.now', (now) => now?.playing ?? false);

  if (connection === 'disconnected') {
    return (
      <div className="dk-head dk-head--state" data-ui="tray-disconnected">
        <div className="dk-meta">
          <div className="dk-title">{t('disconnected')}</div>
          <div className="dk-artist">{t('disconnectedHint')}</div>
        </div>
        <div className="dk-cta-strip">
          <Button variant="primary" size="md" onClick={reconnect}>
            {t('reconnect')}
          </Button>
          <Button
            variant="ghost"
            size="md"
            onClick={() => void rpc('tray.show_window').catch(() => {})}
          >
            {t('openApp')}
          </Button>
        </div>
      </div>
    );
  }

  if (!trackUrn) {
    return (
      <div className="dk-head dk-head--state" data-ui="tray-empty">
        <div className="dk-meta">
          <div className="dk-title">{t('nothingPlaying')}</div>
          <div className="dk-artist">{t('nothingPlayingHint')}</div>
        </div>
        <div className="dk-cta-strip">
          <Button
            variant="primary"
            size="md"
            icon={<WaveIcon size={13} />}
            onClick={() => void rpc('library.play_featured').catch(() => {})}
          >
            {t('playWave')}
          </Button>
          <Button
            variant="ghost"
            size="md"
            onClick={() => void rpc('tray.show_window').catch(() => {})}
          >
            {t('openApp')}
          </Button>
        </div>
      </div>
    );
  }

  return <DeckTrackRow urn={trackUrn} playing={playing} />;
});
