import { type KeyboardEvent, memo, useCallback, useMemo, useState } from 'react';
import { rpc, usePageVisible } from '../../core';
import type {
  BackdropPresetView,
  ChatBackdropDialogView,
  ChatBackdropStoredItemView,
} from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { navigate } from '../../router';
import { CloseIcon, usePerfGates } from '../../ui';
import { moveInGrid } from './format';
import { PhotoTile, StoredTile } from './PhotoTiles';
import { PickerFooter } from './PickerFooter';
import { type PickerFocus, PickerPreview } from './PickerPreview';
import { SheetTitle, StoredSheet } from './StoredSheet';
import { NoneTile, PresetTile } from './Tile';

function defaultFocus(view: ChatBackdropDialogView): PickerFocus {
  const preset = view.presets.find((p) => p.id === view.currentKey);
  if (preset) return { kind: 'preset', preset };
  if (view.currentKey === 'photo') return { kind: 'photo' };
  return { kind: 'none' };
}

export const BackdropPicker = memo(function BackdropPicker({
  view,
  onClose,
}: {
  view: ChatBackdropDialogView;
  onClose: () => void;
}) {
  const t = useT();
  const visible = usePageVisible();
  const perf = usePerfGates();
  const motionFps = perf.light ? 0 : perf.glow ? 30 : 15;
  const liveTiles = visible && !perf.light;
  const [hovered, setHovered] = useState<PickerFocus | null>(null);
  const focus = useMemo(() => hovered ?? defaultFocus(view), [hovered, view]);

  const choosePreset = useCallback((preset: string | null) => {
    void rpc('ui.chat_backdrop_set', { preset }).catch(() => {});
  }, []);

  const pickPhoto = useCallback(() => {
    setHovered({ kind: 'photo' });
    if (!view.imageActs) return;
    if (view.photo.kind === 'failed') {
      void rpc('ui.chat_backdrop_retry').catch(() => {});
    } else {
      void rpc('ui.chat_backdrop_pick').catch(() => {});
    }
  }, [view.imageActs, view.photo.kind]);

  const conv = view.conversationId;
  const shownMedia = view.photo.kind === 'current' ? view.photo.mediaId : null;
  const onImgFail = useCallback(() => {
    if (!conv || !shownMedia) return;
    void rpc('ui.chat_backdrop_img_failed', { conv, mediaId: shownMedia }).catch(() => {});
  }, [conv, shownMedia]);

  const openStored = useCallback(() => {
    if (!view.imageActs) return;
    void rpc('ui.chat_backdrop_stored_open').catch(() => {});
  }, [view.imageActs]);

  const closeStored = useCallback(() => {
    void rpc('ui.chat_backdrop_stored_close').catch(() => {});
  }, []);

  const onStoredPick = useCallback((item: ChatBackdropStoredItemView) => {
    setHovered({ kind: 'stored', src: item.imageSrc });
    void rpc('ui.chat_backdrop_stored_pick', {
      source: item.conversationId,
      mediaId: item.id,
    }).catch(() => {});
  }, []);

  const onStoredPreview = useCallback((item: ChatBackdropStoredItemView) => {
    setHovered({ kind: 'stored', src: item.imageSrc });
  }, []);

  const onPhotoInstead = useCallback(() => {
    void rpc('ui.chat_backdrop_stored_close').catch(() => {});
    void rpc('ui.chat_backdrop_pick').catch(() => {});
  }, []);

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (view.storedOpen && event.key === 'Escape') {
      event.stopPropagation();
      closeStored();
    }
  };

  const closed = !view.waiting && !view.presetsEnabled;

  return (
    <ProfileScope id="chat-backdrop-picker">
      <div
        data-ui="chat-backdrop-picker"
        data-lock={view.lock ?? undefined}
        onKeyDown={onKeyDown}
        className="ch-bg-picker"
      >
        <div className="ch-bg-picker__head">
          {view.storedOpen ? (
            <SheetTitle onBack={closeStored} />
          ) : (
            <h2 className="ch-bg-picker__title">{t('chBgTitle')}</h2>
          )}
          <button
            type="button"
            className="ch-bg-picker__close"
            aria-label={t('chBgDone')}
            onClick={onClose}
          >
            <CloseIcon size={14} />
          </button>
        </div>

        <PickerPreview
          focus={focus}
          photo={view.photo}
          onImgFail={onImgFail}
          coverRaw={view.coverRaw}
          title={view.title}
          count={view.count}
          motionFps={motionFps}
        />

        {view.storedOpen ? (
          <StoredSheet onPick={onStoredPick} onPreview={onStoredPreview} onPhoto={onPhotoInstead} />
        ) : (
          <div className="ch-bg-picker__body">
            <div
              role="group"
              aria-label={t('chBgTitle')}
              aria-busy={view.waiting}
              onKeyDown={moveInGrid}
              className="ch-bg-grid"
            >
              <NoneTile
                coverRaw={view.coverRaw}
                current={view.currentKey === 'none'}
                pending={view.pendingKey === 'none'}
                disabled={view.waiting || closed}
                onPick={() => {
                  setHovered({ kind: 'none' });
                  choosePreset(null);
                }}
                onFocus={() => setHovered({ kind: 'none' })}
              />
              <PhotoTile
                state={view.photo}
                current={view.currentKey === 'photo'}
                disabled={view.imageDisabled}
                starred={view.lock === 'star'}
                onPick={pickPhoto}
                onFocus={() => setHovered({ kind: 'photo' })}
                onImgFail={onImgFail}
              />
              <StoredTile
                state={view.photo}
                disabled={view.imageDisabled}
                starred={view.lock === 'star'}
                onPick={openStored}
                onFocus={() =>
                  setHovered((cur) =>
                    cur?.kind === 'stored' ? cur : { kind: 'stored', src: null },
                  )
                }
              />
              {view.presets.map((preset: BackdropPresetView) => (
                <PresetTile
                  key={preset.id}
                  preset={preset}
                  live={liveTiles}
                  current={view.currentKey === preset.id}
                  pending={view.pendingKey === preset.id}
                  disabled={view.waiting || closed}
                  onPick={() => {
                    setHovered({ kind: 'preset', preset });
                    choosePreset(preset.id);
                  }}
                  onFocus={() => setHovered({ kind: 'preset', preset })}
                />
              ))}
            </div>

            <PickerFooter
              lock={view.lock}
              scene={view.scene}
              waiting={view.waiting}
              problem={view.problem}
              uploadingPercent={view.uploadingPercent}
              onRetry={() => void rpc('ui.chat_backdrop_retry').catch(() => {})}
              onPhoto={() => void rpc('ui.chat_backdrop_pick').catch(() => {})}
              onStored={openStored}
              onStorage={() => {
                onClose();
                navigate('/chats/storage');
              }}
              onDrop={view.canDrop ? () => void rpc('ui.chat_backdrop_stop').catch(() => {}) : null}
              onStar={onClose}
            />
          </div>
        )}
      </div>
    </ProfileScope>
  );
});
