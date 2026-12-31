import { memo, useCallback, useEffect, useRef } from 'react';
import { rpc, useMobileUi, useSlice } from '../core';
import type { PlayerNow } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import * as socket from '../core/socket';
import * as store from '../core/store';
import { useT } from '../i18n';
import { SoundBtn } from '../sound/SoundBtn';
import { TogetherButton } from '../together/TogetherButton';
import { IconButton, LyricsIcon, QueueIcon, Slider } from '../ui';
import { VoiceMicButton } from '../voice/VoiceMicButton';

const VOLUME_SNAPS = [50, 100] as const;

function readVolume(): number {
  const now = store.get('player.now') as PlayerNow | undefined;
  return now?.volume ?? 100;
}

function subscribeVolume(listener: () => void): () => void {
  const stop = store.listen('player.now', listener);
  const release = socket.hold('player.now');
  return () => {
    stop();
    release();
  };
}

function DynamicVolumeSvg() {
  return (
    <svg
      width="16"
      height="16"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.45"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      className="npb-vol-svg"
    >
      <path d="M2.5 6.3h2.4l3-2.5v8.4l-3-2.5H2.5V6.3Z" fill="currentColor" stroke="none" />
      <path className="npb-vol-x" d="M10.4 6.2 13.6 9.8M13.6 6.2 10.4 9.8" />
      <path className="npb-vol-w1" d="M10.4 6.1a2.6 2.6 0 0 1 0 3.8" />
      <path className="npb-vol-w2" d="M12.2 4.3a5.1 5.1 0 0 1 0 7.4" />
    </svg>
  );
}

export const PlayerVolume = memo(function PlayerVolume() {
  const t = useT();
  const mobile = useMobileUi();
  const volumeBoost200 = useSlice('settings.desktop', (s) => s?.volume_boost_200 ?? false);
  const volumeMax = volumeBoost200 ? 200 : 150;
  const rootRef = useRef<HTMLDivElement | null>(null);
  const muteRef = useRef<HTMLButtonElement>(null);
  const labelInlineRef = useRef<HTMLSpanElement | null>(null);
  const labelPopRef = useRef<HTMLSpanElement | null>(null);

  const paintChrome = useCallback((vol: number) => {
    const level = vol <= 0 ? '0' : vol < 50 ? 'low' : 'high';
    const warn = vol > 100;
    if (rootRef.current) {
      rootRef.current.dataset.vol = level;
      rootRef.current.toggleAttribute('data-warn', warn);
    }
    const text = `${Math.round(vol)}%`;
    if (labelInlineRef.current && labelInlineRef.current.textContent !== text) {
      labelInlineRef.current.textContent = text;
    }
    if (labelPopRef.current && labelPopRef.current.textContent !== text) {
      labelPopRef.current.textContent = text;
    }
  }, []);

  useEffect(() => {
    paintChrome(readVolume());
    return subscribeVolume(() => paintChrome(readVolume()));
  }, [paintChrome]);

  const onVolumeChange = useCallback(
    (next: number) => {
      paintChrome(next);
      void rpc('player.set_volume', { volume: next }).catch(() => {});
    },
    [paintChrome],
  );

  const onReset = useCallback(() => {
    paintChrome(100);
    void rpc('player.reset_volume').catch(() => {});
  }, [paintChrome]);

  if (mobile) return null;

  return (
    <div ref={rootRef} className="npb-vol-group" data-vol="high">
      <div className="npb-vol">
        <button
          type="button"
          ref={muteRef}
          className="npb-btn npb-vol-mute"
          aria-label={t('volume')}
          title={t('mute')}
          onClick={() => void rpc('player.toggle_mute').catch(() => {})}
        >
          <DynamicVolumeSvg />
        </button>
        <div className="npb-vol-pop" data-no-drag="">
          <div className="npb-vol-pop__card">
            <span ref={labelPopRef} className="npb-vol-num">
              {Math.round(readVolume())}%
            </span>
            <Slider
              orientation="vertical"
              readValue={readVolume}
              subscribeValue={subscribeVolume}
              min={0}
              max={volumeMax}
              snapPoints={VOLUME_SNAPS}
              warnAbove={100}
              ariaLabel={t('volume')}
              title={t('volumeResetHint')}
              dataUi="volume"
              className="npb-vol-vert"
              formatTip={null}
              onChange={onVolumeChange}
              onDoubleClick={onReset}
            />
          </div>
        </div>
      </div>

      <div className="npb-vol-slider" data-no-drag="">
        <Slider
          orientation="horizontal"
          wheelTarget={muteRef}
          readValue={readVolume}
          subscribeValue={subscribeVolume}
          min={0}
          max={volumeMax}
          snapPoints={VOLUME_SNAPS}
          warnAbove={100}
          ariaLabel={t('volume')}
          title={t('volumeResetHint')}
          dataUi="volume"
          className="npb-vol-horiz"
          formatTip={null}
          onChange={onVolumeChange}
          onDoubleClick={onReset}
        />
        <span ref={labelInlineRef} className="npb-vol-num">
          {Math.round(readVolume())}%
        </span>
      </div>
    </div>
  );
});

export const LyricsBtn = memo(function LyricsBtn() {
  const t = useT();
  const open = useSlice('ui.shell', (s) => s?.lyrics_open ?? false);
  return (
    <IconButton
      variant="ghost"
      size="md"
      round
      active={open}
      aria-pressed={open}
      aria-label={t('lyrics')}
      title={t('lyrics')}
      data-ui="player-lyrics"
      className="npb-btn"
      icon={<LyricsIcon size={16} />}
      onClick={() => void rpc('ui.toggle_lyrics').catch(() => {})}
    />
  );
});

export const QueueBtn = memo(function QueueBtn() {
  const t = useT();
  const open = useSlice('ui.shell', (s) => s?.queue_open ?? false);
  return (
    <IconButton
      variant="ghost"
      size="md"
      round
      active={open}
      aria-pressed={open}
      aria-label={t('queue')}
      title={t('queue')}
      data-ui="player-queue"
      className="npb-btn"
      icon={<QueueIcon size={16} />}
      onClick={() => void rpc('ui.toggle_queue').catch(() => {})}
    />
  );
});

export const PlayerTools = memo(function PlayerTools() {
  return (
    <div data-ui="player-zone" data-zone="right" className="npb-tool-btns">
      <ProfileScope id="together-button">
        <TogetherButton />
      </ProfileScope>
      <ProfileScope id="voice-mic">
        <VoiceMicButton />
      </ProfileScope>
      <SoundBtn />
      <LyricsBtn />
      <QueueBtn />
      <span className="npb-sep" aria-hidden="true" />
      <PlayerVolume />
    </div>
  );
});
