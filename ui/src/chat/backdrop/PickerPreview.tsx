import { memo, useState } from 'react';
import { backdropPresetOf } from '../../assets/backdrops';
import type { BackdropPhotoStateView, BackdropPresetView } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import {
  ImageIcon,
  imageProxyUrl,
  LoaderIcon,
  MusicNoteIcon,
  UploadIcon,
  UsersIcon,
  usePerfGates,
} from '../../ui';
import { BackdropStage } from './BackdropStage';
import { presetLabelKey } from './format';

export type PickerFocus =
  | { kind: 'preset'; preset: BackdropPresetView }
  | { kind: 'none' }
  | { kind: 'photo' }
  | { kind: 'stored'; src: string | null };

function CoverGround({ coverRaw }: { coverRaw: string | null }) {
  const perf = usePerfGates();
  const blur = Math.round(30 * perf.blurScale);
  const cover = imageProxyUrl(coverRaw, 't200x200');
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  return (
    <div aria-hidden="true" className="ch-bg-prev__cover">
      {cover && blur > 0 && brokenSrc !== cover && (
        <img
          src={cover}
          alt=""
          onError={() => setBrokenSrc(cover)}
          className="ch-bg-prev__cover-img"
          style={{ filter: `blur(${blur}px) saturate(1.5)` }}
        />
      )}
      <div className="ch-bg-prev__cover-glow" />
    </div>
  );
}

function PreviewGround({
  focus,
  photo,
  coverRaw,
  motionFps,
  onImgFail,
}: {
  focus: PickerFocus;
  photo: BackdropPhotoStateView;
  coverRaw: string | null;
  motionFps: number;
  onImgFail: () => void;
}) {
  if (focus.kind === 'preset') {
    const asset = backdropPresetOf(focus.preset.id);
    if (!asset) return <CoverGround coverRaw={coverRaw} />;
    return (
      <BackdropStage
        key={focus.preset.id}
        src={asset.image}
        light={focus.preset.light}
        motion={focus.preset.tone}
        motionFps={motionFps}
      />
    );
  }
  if (focus.kind === 'none') return <CoverGround coverRaw={coverRaw} />;
  if (focus.kind === 'stored' && focus.src) {
    return <BackdropStage key={focus.src} src={focus.src} motion={null} />;
  }
  if (focus.kind === 'photo' && photo.kind === 'current') {
    return <BackdropStage key={photo.src} src={photo.src} motion={null} onFail={onImgFail} />;
  }
  return (
    <div aria-hidden="true" className="ch-bg-prev__placeholder">
      {focus.kind === 'stored' ? (
        <ImageIcon size={26} />
      ) : photo.kind === 'waiting' || photo.kind === 'uploading' ? (
        <LoaderIcon size={26} className="ch-spin" />
      ) : (
        <UploadIcon size={26} />
      )}
    </div>
  );
}

export const PickerPreview = memo(function PickerPreview({
  focus,
  photo,
  coverRaw,
  title,
  count,
  motionFps,
  onImgFail,
}: {
  focus: PickerFocus;
  photo: BackdropPhotoStateView;
  coverRaw: string | null;
  title: string;
  count: number | null;
  motionFps: number;
  onImgFail: () => void;
}) {
  const t = useT();
  const name =
    focus.kind === 'preset'
      ? t(presetLabelKey(focus.preset.id))
      : focus.kind === 'none'
        ? t('chBgNone')
        : focus.kind === 'stored'
          ? t('chBgStored')
          : t('chBgPhoto');

  return (
    <div className="ch-bg-prev">
      <PreviewGround
        focus={focus}
        photo={photo}
        coverRaw={coverRaw}
        motionFps={motionFps}
        onImgFail={onImgFail}
      />
      <div className="ch-bg-prev__body">
        <div className="ch-bg-prev__head">
          <span className="ch-bg-prev__title">{title || t('chBgTitle')}</span>
          {count !== null && (
            <span className="ch-bg-prev__count">
              <UsersIcon size={11} />
              {count}
            </span>
          )}
        </div>
        <div className="ch-bg-prev__bubbles">
          <span className="ch-bg-prev__bub-in">{name}</span>
          <span className="ch-bg-prev__bub-out">
            <MusicNoteIcon size={13} />
          </span>
        </div>
      </div>
    </div>
  );
});
