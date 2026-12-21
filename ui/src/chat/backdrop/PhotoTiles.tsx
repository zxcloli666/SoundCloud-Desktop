import { memo, useState } from 'react';
import type { BackdropPhotoStateView } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { ImageIcon, LoaderIcon, RotateCcwIcon, UploadIcon } from '../../ui';
import { formatClockSeconds } from './format';
import { Tile } from './Tile';

function UploadRing({ percent }: { percent: number }) {
  const radius = 15;
  const length = 2 * Math.PI * radius;
  return (
    <svg viewBox="0 0 36 36" className="ch-bg-ring" aria-hidden="true">
      <circle
        cx="18"
        cy="18"
        r={radius}
        fill="none"
        strokeWidth="3"
        className="ch-bg-ring__track"
      />
      <circle
        cx="18"
        cy="18"
        r={radius}
        fill="none"
        strokeWidth="3"
        strokeLinecap="round"
        className="ch-bg-ring__fill"
        strokeDasharray={length}
        strokeDashoffset={length * (1 - Math.max(0.04, percent / 100))}
      />
    </svg>
  );
}

export const PhotoTile = memo(function PhotoTile({
  state,
  current,
  disabled,
  starred,
  onPick,
  onFocus,
  onImgFail,
}: {
  state: BackdropPhotoStateView;
  current: boolean;
  disabled: boolean;
  starred: boolean;
  onPick: () => void;
  onFocus: () => void;
  onImgFail: () => void;
}) {
  const t = useT();
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  const label =
    state.kind === 'cooldown'
      ? t('chBgPhotoIn', { time: formatClockSeconds(state.left_s) })
      : t('chBgPhoto');

  return (
    <Tile
      label={label}
      ui="chat-backdrop-photo"
      current={current}
      pending={false}
      disabled={disabled}
      starred={starred}
      onPick={onPick}
      onFocus={onFocus}
    >
      <span className="ch-bg-tile__dashed" />
      {state.kind === 'current' && brokenSrc !== state.src && (
        <>
          <img
            src={state.src}
            alt=""
            draggable={false}
            onError={() => {
              setBrokenSrc(state.src);
              onImgFail();
            }}
            className="ch-bg-tile__photo-img"
          />
          <span className="ch-bg-tile__shade" />
        </>
      )}
      <span className="ch-bg-tile__center">
        {state.kind === 'uploading' ? (
          <>
            <UploadRing percent={state.percent} />
            <span className="ch-bg-tile__text is-num">
              {t('chBgPercent', { percent: state.percent })}
            </span>
          </>
        ) : state.kind === 'waiting' ? (
          <>
            <LoaderIcon size={16} className="ch-spin" />
            <span className="ch-bg-tile__text">{t('chBgPhoto')}</span>
          </>
        ) : state.kind === 'failed' ? (
          <>
            <span className="ch-bg-bad">
              <RotateCcwIcon size={16} />
            </span>
            <span className="ch-bg-tile__text">{t('chBgRetry')}</span>
          </>
        ) : state.kind === 'cooldown' ? (
          <>
            <ImageIcon size={16} className="ch-bg-muted" />
            <span className="ch-bg-tile__text is-num">{formatClockSeconds(state.left_s)}</span>
          </>
        ) : (
          <>
            <UploadIcon size={16} />
            <span className="ch-bg-tile__text">{t('chBgPhoto')}</span>
          </>
        )}
      </span>
    </Tile>
  );
});

export const StoredTile = memo(function StoredTile({
  state,
  disabled,
  starred,
  onPick,
  onFocus,
}: {
  state: BackdropPhotoStateView;
  disabled: boolean;
  starred: boolean;
  onPick: () => void;
  onFocus: () => void;
}) {
  const t = useT();
  const cooling = state.kind === 'cooldown';
  const label = cooling
    ? t('chBgStoredIn', { time: formatClockSeconds(state.left_s) })
    : t('chBgStored');

  return (
    <Tile
      label={label}
      ui="chat-backdrop-stored"
      current={false}
      pending={false}
      disabled={disabled}
      starred={starred}
      onPick={onPick}
      onFocus={onFocus}
    >
      <span className="ch-bg-tile__dashed" />
      <span className="ch-bg-tile__center ch-bg-tile__center--pad">
        <ImageIcon size={16} className={cooling ? 'ch-bg-muted' : undefined} />
        <span className={cooling ? 'ch-bg-tile__text is-num' : 'ch-bg-tile__text is-clamp'}>
          {cooling ? formatClockSeconds(state.left_s) : t('chBgStored')}
        </span>
      </span>
    </Tile>
  );
});
