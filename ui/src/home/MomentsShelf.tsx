import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { openTrackMenu } from '../menu';
import { setPendingMomentStart } from '../moments';
import { navigate } from '../router';
import { Button, formatTime, imageProxyUrl, MomentsIcon, SafeImg } from '../ui';
import './MomentsShelf.css';

const FAN_TILTS = [-7, -3.5, 0, 3.5, 7];
const EMPTY_URNS: string[] = [];

const FanTile = memo(function FanTile({ urn, tilt }: { urn: string; tilt: number }) {
  const track = useSlice(`track:${urn}`, (tr) => tr);
  const previewing = useSlice('player.preview', (p) => p?.phase === 'playing' && p.urn === urn);
  const cover = imageProxyUrl(track?.artwork_url ?? track?.user.avatar_url, 't300x300');
  const startMs = track?.highlight?.startMs ?? 0;

  const onEnter = useCallback(() => {
    if (!track) return;
    void rpc('preview.play', {
      urn,
      kind: 'hover',
      startMs: track.highlight?.startMs ?? 30_000,
      endMs: track.highlight ? track.highlight.startMs + track.highlight.lengthMs : null,
      fadeInMs: 250,
      crossfadeMs: 200,
      durationMs: track.duration,
      storageQuality: null,
      quality: null,
    }).catch(() => {});
  }, [track, urn]);

  const onOpen = useCallback(() => {
    setPendingMomentStart(urn);
    navigate('/moments');
  }, [urn]);

  return (
    <button
      type="button"
      onClick={onOpen}
      onMouseEnter={onEnter}
      onContextMenu={(e) => openTrackMenu(e, { urn, surface: 'home' })}
      style={{ '--fan-tilt': `${tilt}deg` } as React.CSSProperties}
      className={previewing ? 'hx-fan__tile is-preview' : 'hx-fan__tile'}
    >
      <span className="hx-fan__frame">
        <SafeImg
          src={cover}
          alt=""
          decoding="async"
          className="hx-fan__img"
          fallback={<span className="hx-fan__fb" />}
        />
      </span>
      {track?.highlight && (
        <span data-scheme="dark" className="hx-fan__time">
          {formatTime(startMs / 1000)}
        </span>
      )}
    </button>
  );
});

export const MomentsShelf = memo(function MomentsShelf() {
  const t = useT();
  const urns = useSlice('ui.home_moments', (m) => m?.urns ?? EMPTY_URNS);
  if (urns.length === 0) return null;

  return (
    <section data-ui="moments-station" className="hx-moments">
      <h2 className="hx-heading">{t('homeMomentsTitle')}</h2>
      <div className="hx-moments__panel">
        <div
          className="hx-fan"
          onMouseLeave={() =>
            void rpc('preview.stop', { fadeMs: 200, kind: 'hover' }).catch(() => {})
          }
        >
          {urns.map((urn, i) => (
            <FanTile key={urn} urn={urn} tilt={FAN_TILTS[i] ?? 0} />
          ))}
        </div>
        <Button
          variant="primary"
          size="md"
          icon={<MomentsIcon size={16} />}
          onClick={() => navigate('/moments')}
        >
          {t('homeMomentsOpen')}
        </Button>
      </div>
    </section>
  );
});
