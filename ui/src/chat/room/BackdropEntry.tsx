import { memo, useMemo, useState } from 'react';
import { backdropPresetOf } from '../../assets/backdrops';
import { rpc } from '../../core';
import type { BackdropLuminance } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { ChevronRightIcon, EyeIcon, EyeOffIcon, FlagIcon, ImageIcon, StarIcon } from '../../ui';
import { CARD_TEXT_TONE, scrimAlpha, useSchemeTokens } from '../backdrop/scrim';
import { useOpenRoomChat } from '../openChat';
import { useRoomPopoverClose } from './RoomPopover';

const PRESET_LIGHT: Record<string, BackdropLuminance> = {
  aurora: { mean: 0.0249, low: 0.0062, high: 0.0511 },
  vinyl: { mean: 0.0236, low: 0.0023, high: 0.0695 },
  'sunset-clouds': { mean: 0.0402, low: 0.0057, high: 0.097 },
  'ocean-rays': { mean: 0.039, low: 0.0055, high: 0.0994 },
  dunes: { mean: 0.0558, low: 0.0069, high: 0.1257 },
  'misty-forest': { mean: 0.102, low: 0.0064, high: 0.3028 },
  'snow-lamp': { mean: 0.0334, low: 0.0037, high: 0.0716 },
  satin: { mean: 0.0272, low: 0.0036, high: 0.0655 },
  paper: { mean: 0.6765, low: 0.5946, high: 0.7354 },
  'peach-clouds': { mean: 0.6925, low: 0.564, high: 0.8181 },
  'pastel-lake': { mean: 0.6232, low: 0.4518, high: 0.7748 },
  watercolor: { mean: 0.8116, low: 0.7457, high: 0.8641 },
  'candy-sky': { mean: 0.8355, low: 0.7511, high: 0.9158 },
};

export const BackdropThumb = memo(function BackdropThumb({
  presetId,
}: {
  presetId: string | null;
}) {
  const tokens = useSchemeTokens();
  const asset = backdropPresetOf(presetId);
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  const light = presetId ? PRESET_LIGHT[presetId] : undefined;
  const alpha = useMemo(
    () => (light ? scrimAlpha(light, tokens, CARD_TEXT_TONE) : 0),
    [light, tokens],
  );
  if (!asset || brokenSrc === asset.tile) return null;
  return (
    <>
      <img
        src={asset.tile}
        alt=""
        aria-hidden="true"
        draggable={false}
        decoding="async"
        loading="lazy"
        onError={() => setBrokenSrc(asset.tile)}
        className="ch-rm-thumb__img"
      />
      <span
        aria-hidden="true"
        className="ch-rm-thumb__scrim"
        style={{ background: `rgb(var(--paper) / ${alpha})` }}
      />
    </>
  );
});

export const BackdropEntry = memo(function BackdropEntry({
  isHost,
  starHost,
  presetId,
  hasImage,
  hidden,
  canReport,
  convId,
}: {
  isHost: boolean;
  starHost: boolean;
  presetId: string | null;
  hasImage: boolean;
  hidden: boolean;
  canReport: boolean;
  convId: string | null;
}) {
  const t = useT();
  const closePop = useRoomPopoverClose();
  const openRoom = useOpenRoomChat();
  const preset = backdropPresetOf(presetId);
  const [brokenTile, setBrokenTile] = useState<string | null>(null);
  const showPreset = Boolean(preset && brokenTile !== preset.tile);

  if (isHost) {
    return (
      <button
        type="button"
        className="ch-rm-rule-row"
        onClick={() => {
          closePop();
          openRoom();
          void rpc('ui.chat_backdrop_open', { kind: 'picker', scope: null }).catch(() => {});
        }}
      >
        <span className="ch-rm-muted-ico">
          <ImageIcon size={14} />
        </span>
        <span className="ch-rm-rule-label">{t('chBgTitle')}</span>
        {starHost ? (
          <span className="ch-rm-bg-swatch">
            {showPreset && preset && (
              <img
                src={preset.tile}
                alt=""
                draggable={false}
                onError={() => setBrokenTile(preset.tile)}
              />
            )}
            {(hasImage || preset) && !showPreset && <ImageIcon size={11} />}
          </span>
        ) : (
          <span className="ch-bg-accent">
            <StarIcon size={11} filled />
          </span>
        )}
        <span className="ch-rm-muted-ico">
          <ChevronRightIcon size={13} />
        </span>
      </button>
    );
  }

  if (!convId || !hasImage) return null;

  return (
    <>
      <button
        type="button"
        className="ch-rm-rule-row"
        onClick={() => {
          closePop();
          void rpc('ui.chat_backdrop_hide', { conv: convId, hidden: !hidden }).catch(() => {});
        }}
      >
        {hidden ? (
          <EyeIcon size={14} className="ch-rm-muted-ico" />
        ) : (
          <EyeOffIcon size={14} className="ch-rm-muted-ico" />
        )}
        <span className="ch-rm-rule-label">{t(hidden ? 'chBgShow' : 'chBgHide')}</span>
      </button>
      {canReport && (
        <button
          type="button"
          className="ch-rm-rule-row"
          onClick={() => {
            closePop();
            void rpc('ui.chat_backdrop_open', { kind: 'report', scope: null }).catch(() => {});
          }}
        >
          <FlagIcon size={14} className="ch-rm-muted-ico" />
          <span className="ch-rm-rule-label">{t('chBgReportEntry')}</span>
        </button>
      )}
    </>
  );
});
