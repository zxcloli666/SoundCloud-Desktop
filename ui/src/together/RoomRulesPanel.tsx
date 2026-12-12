import { memo, useMemo, useState } from 'react';
import { backdropPresetOf } from '../assets/backdrops';
import { rpc } from '../core';
import type { RoomImages } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  ChevronDownIcon,
  ChevronRightIcon,
  ClockIcon,
  ImageIcon,
  LinkIcon,
  MessageCircleIcon,
  SafeImg,
  Segmented,
  type SegmentedOption,
  SettingsIcon,
  StarIcon,
  Switch,
} from '../ui';

const SLOW_VALUES = ['0', '5', '15', '30'] as const;

export const RoomRulesPanel = memo(function RoomRulesPanel({
  chatEnabled,
  links,
  slowModeS,
  roomImages,
  isPublic,
  starHost,
  backdropPreset,
  backdropHasImage,
}: {
  chatEnabled: boolean;
  links: boolean;
  slowModeS: number;
  roomImages: RoomImages;
  isPublic: boolean;
  starHost: boolean;
  backdropPreset: string | null;
  backdropHasImage: boolean;
}) {
  const t = useT();
  const [expanded, setExpanded] = useState(false);
  const preset = backdropPresetOf(backdropPreset);

  const slowOptions = useMemo<ReadonlyArray<SegmentedOption<string>>>(
    () =>
      SLOW_VALUES.map((val) => ({
        value: val,
        label: val === '0' ? t('tgRulesSlowOff') : t('tgRulesSeconds', { value: val }),
      })),
    [t],
  );

  const imageOptions = useMemo<ReadonlyArray<SegmentedOption<RoomImages>>>(() => {
    const base: RoomImages[] = isPublic ? ['mods', 'off'] : ['members', 'mods', 'off'];
    return base.map((value) => ({
      value,
      label: t(
        value === 'members' ? 'tgImagesMembers' : value === 'mods' ? 'tgImagesMods' : 'tgImagesOff',
      ),
    }));
  }, [isPublic, t]);

  return (
    <div className="tg-rules" data-ui="room-rules">
      <button
        type="button"
        className="tg-rule-entry"
        aria-expanded={expanded}
        onClick={() => setExpanded((v) => !v)}
      >
        <span className="tg-muted-ico">
          <SettingsIcon size={14} />
        </span>
        <span className="tg-rule-row__label">{t('tgRulesTitle')}</span>
        <span className="tg-open-entry__chev">
          {expanded ? <ChevronDownIcon size={13} /> : <ChevronRightIcon size={13} />}
        </span>
      </button>

      {expanded && (
        <>
          <div className="tg-rule-row">
            <span className={chatEnabled ? 'tg-accent-ico' : 'tg-muted-ico'}>
              <MessageCircleIcon size={14} />
            </span>
            <span className="tg-rule-row__label">{t('tgRulesChat')}</span>
            <Switch
              checked={chatEnabled}
              label={t('tgRulesChat')}
              onChange={(on) => void rpc('rooms.set_chat_enabled', { on }).catch(() => {})}
            />
          </div>

          {chatEnabled && (
            <>
              <div className="tg-rule-row">
                <span className={links ? 'tg-accent-ico' : 'tg-muted-ico'}>
                  <LinkIcon size={14} />
                </span>
                <span className="tg-rule-row__label">{t('tgRulesLinks')}</span>
                <Switch
                  checked={links}
                  label={t('tgRulesLinks')}
                  onChange={(on) => void rpc('rooms.set_links', { on }).catch(() => {})}
                />
              </div>

              <div className="tg-rule-block">
                <div className="tg-rule-block__head">
                  <span className={slowModeS > 0 ? 'tg-accent-ico' : 'tg-muted-ico'}>
                    <ClockIcon size={13} />
                  </span>
                  <span className="tg-rule-row__label">{t('tgRulesSlow')}</span>
                </div>
                <Segmented
                  ariaLabel={t('tgRulesSlow')}
                  options={slowOptions}
                  value={String(slowModeS)}
                  onChange={(val) =>
                    void rpc('rooms.set_slow_mode', { seconds: Number(val) }).catch(() => {})
                  }
                />
              </div>
            </>
          )}

          <div className="tg-rule-block" data-ui="room-images-policy">
            <div className="tg-rule-block__head">
              <ImageIcon
                size={13}
                className={roomImages !== 'off' && starHost ? 'tg-accent-ico' : 'tg-muted-ico'}
              />
              <span className="tg-rule-row__label">{t('tgImagesTitle')}</span>
              {!starHost && (
                <span
                  className="tg-star-mark"
                  title={t('tgNeedsStar')}
                  aria-label={t('tgNeedsStar')}
                >
                  <StarIcon size={8} filled />
                </span>
              )}
            </div>
            <Segmented
              ariaLabel={t('tgImagesTitle')}
              options={imageOptions}
              value={roomImages}
              onChange={(policy) => void rpc('rooms.set_images', { policy }).catch(() => {})}
            />
          </div>
        </>
      )}

      <button
        type="button"
        className="tg-rule-entry"
        onClick={() => {
          void rpc('ui.together_set_open', { open: false, view: null }).catch(() => {});
          void rpc('ui.chat_backdrop_open', { kind: 'picker', scope: null }).catch(() => {});
        }}
      >
        <ImageIcon size={14} className="tg-muted-ico" />
        <span className="tg-rule-row__label">{t('tgBgTitle')}</span>
        {starHost ? (
          <span className="tg-bg-swatch">
            {preset && <SafeImg src={preset.tile} alt="" draggable={false} />}
            {backdropHasImage && !preset && <ImageIcon size={11} />}
          </span>
        ) : (
          <span className="tg-star-mark" title={t('tgNeedsStar')} aria-label={t('tgNeedsStar')}>
            <StarIcon size={8} filled />
          </span>
        )}
        <span className="tg-open-entry__chev">
          <ChevronRightIcon size={13} />
        </span>
      </button>
    </div>
  );
});
