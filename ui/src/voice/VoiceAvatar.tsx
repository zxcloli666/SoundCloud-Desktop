import { memo, useId, useRef } from 'react';
import { useSlice } from '../core';
import { SafeImg } from '../ui';
import { MARKS } from './avatars';
import { SPEECH, useLevelDrive } from './level';
import type { VoiceInfo } from './voices';
import './voice.css';

export const VoiceAvatar = memo(function VoiceAvatar({
  voice,
  size,
  speaking = false,
}: {
  voice: VoiceInfo;
  size: number;
  speaking?: boolean;
}) {
  const uid = useId().replace(/:/g, '');
  const perf = useSlice('settings.desktop', (s) => s?.perf_mode ?? 'beauty');
  const pulseRef = useRef<HTMLSpanElement>(null);
  useLevelDrive(pulseRef, SPEECH, speaking);

  const Mark = MARKS[voice.id];
  const shadow =
    perf !== 'light'
      ? `0 ${Math.round(size * 0.12)}px ${Math.round(size * 0.4)}px -${Math.round(size * 0.16)}px ${voice.glow}`
      : undefined;

  return (
    <span
      data-ui="voice-avatar"
      data-scheme="dark"
      className="vx-avatar"
      style={{ width: size, height: size }}
    >
      <span ref={pulseRef} className="vx-avatar__pulse">
        {speaking &&
          [0, 1].map((i) => (
            <span
              key={i}
              aria-hidden="true"
              className="vx-avatar__ripple"
              style={{
                border: `1.5px solid ${voice.glow}`,
                animation: `vx-ripple 1.8s var(--ease-apple) ${i * 0.9}s infinite`,
              }}
            />
          ))}
        {speaking && (
          <span
            aria-hidden="true"
            className="vx-avatar__ring"
            style={{ border: `2px solid ${voice.glow}` }}
          />
        )}
        <span
          className={speaking ? 'vx-avatar__body is-speaking' : 'vx-avatar__body'}
          style={{ boxShadow: shadow }}
        >
          {voice.image ? (
            <>
              <SafeImg
                src={voice.image}
                alt=""
                draggable={false}
                className="vx-avatar__img"
                fallback={<Mark uid={uid} idle={perf === 'beauty'} />}
              />
              <span aria-hidden="true" className="vx-avatar__inset" />
            </>
          ) : (
            <Mark uid={uid} idle={perf === 'beauty'} />
          )}
        </span>
      </span>
    </span>
  );
});
