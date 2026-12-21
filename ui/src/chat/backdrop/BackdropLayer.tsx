import { memo, useCallback } from 'react';
import { backdropPresetOf } from '../../assets/backdrops';
import { rpc, useSlice } from '../../core';
import { BackdropStage } from './BackdropStage';

export const BackdropLayer = memo(function BackdropLayer({ convId }: { convId: string | null }) {
  const key: `ui_chat_backdrop:${string}` = convId
    ? `ui_chat_backdrop:${convId}`
    : 'ui_chat_backdrop:';
  const shown = useSlice(key, (b) => (convId ? (b?.shown ?? null) : null));
  const held = useSlice(key, (b) => Boolean(convId && b?.held));
  const motionFps = useSlice(key, (b) => (convId ? (b?.motion_fps ?? 30) : 0));

  const onFail = useCallback(() => {
    if (!convId || shown?.kind !== 'image') return;
    void rpc('ui.chat_backdrop_img_failed', {
      conv: convId,
      media_id: shown.media_id,
    }).catch(() => {});
  }, [convId, shown]);

  if (!convId || !shown || shown.kind === 'none') return null;

  if (shown.kind === 'preset') {
    const asset = backdropPresetOf(shown.id);
    if (!asset) return null;
    return (
      <BackdropStage
        key={shown.id}
        src={asset.image}
        light={shown.light}
        motion={shown.tone}
        motionFps={motionFps}
        held={held}
      />
    );
  }

  if (shown.face !== 'image') return null;

  return (
    <BackdropStage
      key={shown.src}
      src={shown.src}
      placeholder={shown.placeholder}
      light={shown.light}
      motion={null}
      onFail={onFail}
    />
  );
});
