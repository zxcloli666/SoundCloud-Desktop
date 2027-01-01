import { memo, useState } from 'react';
import { rpc, useCapabilities, useSlice } from '../../core';
import type { RoomArtworkChoiceView } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { navigate } from '../../router';
import {
  AlertCircleIcon,
  Button,
  CheckIcon,
  ImageIcon,
  imageProxyUrl,
  LoaderIcon,
  RefreshIcon,
  RotateCcwIcon,
  StarIcon,
} from '../../ui';
import { accentColor, accentInk, COVER_ACCENTS } from './accents';
import { useRoomPopoverClose } from './RoomPopover';

function coverIssueKey(code: string): MessageKey {
  if (code === 'room_star_required' || code === 'star_required') return 'chRmPerksCoverNeedStar';
  if (code === 'invalid') return 'chRmPerksCoverInvalid';
  if (code === 'request_limit') return 'chRmPerksCoverLimited';
  return 'chRmPerksCoverFailed';
}

const CoverChoiceThumb = memo(function CoverChoiceThumb({ src }: { src: string | null }) {
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  if (!src || brokenSrc === src) {
    return <ImageIcon size={14} />;
  }
  return <img src={src} alt="" decoding="async" loading="lazy" onError={() => setBrokenSrc(src)} />;
});

export const CoverPickerBody = memo(function CoverPickerBody({ onClose }: { onClose: () => void }) {
  const t = useT();
  const caps = useCapabilities();
  const closeParent = useRoomPopoverClose();
  const view = useSlice('ui.chat_room_cover', (c) => c);
  const [draftUrl, setDraftUrl] = useState<string | null>(view?.current_url ?? null);
  const [draftAccent, setDraftAccent] = useState<number>(view?.current_accent ?? 0);
  const [brokenPreview, setBrokenPreview] = useState<string | null>(null);
  const [resetting, setResetting] = useState(false);

  if (!view?.open) return null;

  const chosen = view.choices.find((c) => c.url === draftUrl) ?? null;
  const previewSrc = imageProxyUrl(draftUrl ?? view.track_cover_raw, 't200x200');
  const accentHex = draftUrl ? accentColor(draftAccent) : null;
  const changed =
    draftUrl !== null && (draftUrl !== view.current_url || draftAccent !== view.current_accent);

  const save = (cover: { url: string; accent: number } | null) => {
    setResetting(cover === null);
    void rpc('ui.chat_room_cover_apply', { cover }).catch(() => {});
  };
  const busy = view.saving !== null || view.wait_s > 0;

  return (
    <div data-ui="room-cover-picker" className="ch-rm-cp">
      <div className="ch-rm-cp__prev">
        <div
          className="ch-rm-cp__prev-tint"
          style={{
            background: `linear-gradient(150deg, color-mix(in srgb, ${accentHex ?? 'var(--color-accent)'} 42%, transparent), transparent 75%)`,
          }}
        />
        <div className="ch-rm-cp__prev-in">
          <div
            className={chosen?.kind === 'avatar' ? 'ch-rm-cp__art is-round' : 'ch-rm-cp__art'}
            style={{ boxShadow: `0 6px 18px -6px ${accentHex ?? 'var(--color-accent)'}` }}
          >
            {previewSrc && brokenPreview !== previewSrc ? (
              <img src={previewSrc} alt="" onError={() => setBrokenPreview(previewSrc)} />
            ) : (
              <ImageIcon size={16} />
            )}
          </div>
          <div className="ch-rm-cp__prev-meta">
            <p className="ch-rm-cp__prev-title">
              <span>{t('chRmPerksCoverTitle')}</span>
              {view.star_state !== 'star' && (
                <span className="ch-rm-star-mark">
                  <StarIcon size={9} filled />
                </span>
              )}
            </p>
            <p className="ch-rm-cp__prev-sub">
              {chosen?.label || t(draftUrl ? 'chRmPerksCoverCustom' : 'chRmPerksCoverTrack')}
            </p>
          </div>
        </div>
      </div>

      <div className="ch-rm-cp__scroll">
        {view.loading ? (
          <div className="ch-rm-cp__grid">
            {Array.from({ length: 8 }, (_, i) => (
              <span key={i} className="ch-rm-cp__skel" />
            ))}
          </div>
        ) : view.failed ? (
          <div className="ch-rm-cp__state">
            <p>{t('chRmPerksCoverLoadFailed')}</p>
            <button
              type="button"
              className="ch-rm-cp__pill"
              onClick={() => void rpc('ui.chat_room_cover_retry').catch(() => {})}
            >
              <RefreshIcon size={11} />
              <span>{t('chRmPerksCoverRetry')}</span>
            </button>
          </div>
        ) : view.choices.length === 0 ? (
          <div className="ch-rm-cp__state">
            <ImageIcon size={16} />
            <p>{t('chRmPerksCoverEmpty')}</p>
          </div>
        ) : (
          <div role="radiogroup" className="ch-rm-cp__grid">
            {view.choices.map((item: RoomArtworkChoiceView) => {
              const selected = draftUrl === item.url;
              const thumb = imageProxyUrl(item.url, 't200x200');
              return (
                <button
                  key={item.url}
                  type="button"
                  role="radio"
                  aria-checked={selected}
                  title={item.label}
                  onClick={() => {
                    setResetting(false);
                    setDraftUrl(item.url);
                  }}
                  className={selected ? 'ch-rm-cp__tile is-on' : 'ch-rm-cp__tile'}
                  style={
                    selected ? { boxShadow: `0 0 0 2px ${accentColor(draftAccent)}` } : undefined
                  }
                >
                  <CoverChoiceThumb src={thumb} />
                  {selected && (
                    <span
                      className="ch-rm-cp__tile-chk"
                      style={{
                        background: accentColor(draftAccent),
                        color: accentInk(draftAccent),
                      }}
                    >
                      <CheckIcon size={10} />
                    </span>
                  )}
                </button>
              );
            })}
          </div>
        )}
      </div>

      <div
        role="radiogroup"
        aria-label={t('chRmPerksCoverAccent')}
        className={draftUrl === null ? 'ch-rm-cp__swatches is-dim' : 'ch-rm-cp__swatches'}
      >
        {COVER_ACCENTS.map((hex, index) => {
          const on = index === draftAccent;
          return (
            <button
              key={hex}
              type="button"
              role="radio"
              aria-checked={on}
              aria-label={t('chRmPerksCoverAccentN', { value: index + 1 })}
              disabled={draftUrl === null}
              onClick={() => {
                setResetting(false);
                setDraftAccent(index);
              }}
              className={on ? 'ch-rm-cp__dot is-on' : 'ch-rm-cp__dot'}
              style={{
                background: hex,
                color: accentInk(index),
                boxShadow: on ? `0 0 0 2px rgb(var(--surface)), 0 0 0 3.5px ${hex}` : undefined,
              }}
            >
              {on && <CheckIcon size={11} />}
            </button>
          );
        })}
      </div>

      {view.error_code && (
        <div role="alert" className="ch-rm-cp__err">
          <AlertCircleIcon size={13} />
          <span className="ch-rm-cp__err-txt">{t(coverIssueKey(view.error_code))}</span>
          {view.error_code === 'invalid' ? (
            <button type="button" className="ch-rm-cp__pill" onClick={() => setDraftUrl(null)}>
              {t('chRmPerksCoverPickOther')}
            </button>
          ) : view.error_code !== 'room_star_required' && view.error_code !== 'star_required' ? (
            <button
              type="button"
              className="ch-rm-cp__pill"
              disabled={busy || (!resetting && !draftUrl)}
              onClick={() =>
                resetting ? save(null) : draftUrl && save({ url: draftUrl, accent: draftAccent })
              }
            >
              {view.wait_s > 0
                ? t('chRmPerksCoverWait', { value: view.wait_s })
                : t('chRmPerksCoverRetry')}
            </button>
          ) : null}
        </div>
      )}

      <div className="ch-rm-cp__foot">
        {view.star_state === 'star' && view.current_url && (
          <button
            type="button"
            disabled={busy}
            onClick={() => save(null)}
            className="ch-rm-cp__reset"
          >
            {view.saving === 'reset' ? (
              <LoaderIcon size={12} className="ch-bg-spin" />
            ) : (
              <RotateCcwIcon size={12} />
            )}
            <span>{t('chRmPerksCoverReset')}</span>
          </button>
        )}
        <span className="ch-rm-cp__spacer" />
        {view.star_state === 'star' ? (
          <button
            type="button"
            disabled={!changed || busy}
            onClick={() => draftUrl && save({ url: draftUrl, accent: draftAccent })}
            className="ch-rm-cp__apply"
            style={{
              background: accentColor(draftAccent),
              color: accentInk(draftAccent),
            }}
          >
            {view.saving === 'set' ? (
              <LoaderIcon size={12} className="ch-bg-spin" />
            ) : (
              <CheckIcon size={12} />
            )}
            <span>{t('chRmPerksCoverApply')}</span>
          </button>
        ) : caps.payments ? (
          <Button
            variant="primary"
            size="sm"
            onClick={() => {
              onClose();
              closeParent();
              navigate('/star');
            }}
          >
            STAR
          </Button>
        ) : null}
      </div>
    </div>
  );
});
