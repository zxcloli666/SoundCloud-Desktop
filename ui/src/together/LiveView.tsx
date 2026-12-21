import { memo, useCallback, useEffect, useMemo, useState } from 'react';
import { backdropPresetOf } from '../assets/backdrops';
import { rpc, useSlice } from '../core';
import type { RoomCrossfade } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import {
  CheckIcon,
  CopyIcon,
  EyeIcon,
  EyeOffIcon,
  FlagIcon,
  GlobeIcon,
  PowerIcon,
  SafeImg,
  Segmented,
  type SegmentedOption,
  Switch,
} from '../ui';
import { MemberList } from './MemberList';
import { NowShared } from './NowShared';
import { RoomRulesPanel } from './RoomRulesPanel';
import { SyncBadge } from './SyncBadge';

const COPIED_MS = 1600;

const CodeCard = memo(function CodeCard({
  code,
  inviteText,
}: {
  code: string;
  inviteText: string;
}) {
  const t = useT();
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return;
    const timer = window.setTimeout(() => setCopied(false), COPIED_MS);
    return () => window.clearTimeout(timer);
  }, [copied]);

  const copy = useCallback(() => {
    const text = inviteText || code;
    if (!text) return;
    void navigator.clipboard
      .writeText(text)
      .then(() => setCopied(true))
      .catch(() => {});
  }, [code, inviteText]);

  return (
    <div className="tg-code-card">
      <div className="tg-code-card__glow" aria-hidden="true" />
      <p className="tg-code-card__label">{t('tgCode')}</p>
      <div className="tg-code-card__row">
        <span className="tg-code-card__val">{code}</span>
        <button
          type="button"
          onClick={copy}
          className={copied ? 'tg-copy-btn is-copied' : 'tg-copy-btn'}
        >
          {copied ? <CheckIcon size={13} /> : <CopyIcon size={13} />}
          <span>{t(copied ? 'tgCopied' : 'tgInvite')}</span>
        </button>
      </div>
    </div>
  );
});

const RoomVisibility = memo(function RoomVisibility({
  isPublic,
  isHost,
}: {
  isPublic: boolean;
  isHost: boolean;
}) {
  const t = useT();
  const [busy, setBusy] = useState(false);
  if (!isHost && !isPublic) return null;

  const toggle = (next: boolean) => {
    setBusy(true);
    void rpc('rooms.set_public', { public: next })
      .catch(() => {})
      .finally(() => setBusy(false));
  };

  return (
    <div className="tg-vis">
      <span className={isPublic ? 'tg-accent-ico' : 'tg-muted-ico'}>
        <GlobeIcon size={15} />
      </span>
      <div className="tg-vis__meta">
        <p className="tg-vis__title">{t('tgPublicRoom')}</p>
        <p className="tg-vis__hint">{t('tgPublicHint')}</p>
      </div>
      {isHost && (
        <Switch checked={isPublic} disabled={busy} label={t('tgPublicRoom')} onChange={toggle} />
      )}
    </div>
  );
});

const CrossfadeChoice = memo(function CrossfadeChoice({ mode }: { mode: RoomCrossfade }) {
  const t = useT();
  const options = useMemo<ReadonlyArray<SegmentedOption<RoomCrossfade>>>(
    () => [
      { value: 'mine', label: t('tgCrossfadeMine') },
      { value: 'room', label: t('tgCrossfadeRoom') },
    ],
    [t],
  );
  return (
    <div className="tg-crossfade">
      <p className="tg-section-label">{t('tgCrossfade')}</p>
      <Segmented
        ariaLabel={t('tgCrossfade')}
        options={options}
        value={mode}
        onChange={(next) => void rpc('rooms.set_crossfade', { mode: next }).catch(() => {})}
      />
    </div>
  );
});

const GuestBackdropActions = memo(function GuestBackdropActions({ hidden }: { hidden: boolean }) {
  const t = useT();
  const convId = useSlice('ui.together_backdrop', (s) => s?.conversation_id ?? null);
  const mediaId = useSlice('ui.together_backdrop', (s) => s?.media_id ?? null);
  if (!convId || !mediaId) return null;
  return (
    <div className="tg-guest-bg">
      <button
        type="button"
        className="tg-rule-entry"
        onClick={() =>
          void rpc('chat.backdrop_hide', {
            conv: convId,
            hidden: !hidden,
          }).catch(() => {})
        }
      >
        {hidden ? <EyeIcon size={14} /> : <EyeOffIcon size={14} />}
        <span className="tg-rule-row__label">{t(hidden ? 'tgBgShow' : 'tgBgHide')}</span>
      </button>
      <button
        type="button"
        className="tg-rule-entry"
        onClick={() => void rpc('ui.together_set_report_open', { open: true }).catch(() => {})}
      >
        <FlagIcon size={14} />
        <span className="tg-rule-row__label">{t('tgBgReportEntry')}</span>
      </button>
    </div>
  );
});

const LiveBackdrop = memo(function LiveBackdrop() {
  const presetId = useSlice('ui.together_live', (s) => s?.backdrop_preset ?? null);
  const imageSrc = useSlice('ui.together_live', (s) => s?.backdrop_image_src ?? null);
  const preset = backdropPresetOf(presetId);
  const bgImage = preset ? preset.tile : imageSrc;
  if (!bgImage) return null;
  return (
    <div className="tg-live__bg" aria-hidden="true">
      <SafeImg src={bgImage} alt="" draggable={false} decoding="async" />
      <span className="tg-live__scrim" />
    </div>
  );
});

const LiveCodeSection = memo(function LiveCodeSection() {
  const code = useSlice('ui.together_live', (s) => s?.code ?? '');
  const inviteText = useSlice('ui.together_live', (s) => s?.invite_text ?? '');
  return <CodeCard code={code} inviteText={inviteText} />;
});

const LiveControlsSection = memo(function LiveControlsSection() {
  const live = useSlice('ui.together_live', (s) => s);
  if (!live?.active) return null;
  return (
    <>
      <RoomVisibility isPublic={live.public} isHost={live.is_host} />
      {live.is_host && live.moderation_enabled && (
        <RoomRulesPanel
          chatEnabled={live.chat_enabled}
          links={live.links}
          slowModeS={live.slow_mode_s}
          roomImages={live.room_images}
          isPublic={live.public}
          starHost={live.star_host}
          backdropPreset={live.backdrop_preset}
          backdropHasImage={live.backdrop_has_image}
        />
      )}
      {!live.is_host && live.backdrop_has_image && (
        <GuestBackdropActions hidden={live.backdrop_hidden} />
      )}
      {!live.is_host && <CrossfadeChoice mode={live.crossfade} />}
    </>
  );
});

const LiveLeaveFooter = memo(function LiveLeaveFooter() {
  const t = useT();
  const endsOnLeave = useSlice('ui.together_live', (s) => s?.ends_on_leave ?? false);
  return (
    <button
      type="button"
      className="tg-leave-btn"
      onClick={() => void rpc('rooms.leave').catch(() => {})}
    >
      <PowerIcon size={14} />
      <span>{t(endsOnLeave ? 'tgEnd' : 'tgLeave')}</span>
    </button>
  );
});

export const LiveView = memo(function LiveView() {
  const t = useT();
  const active = useSlice('ui.together_live', (s) => Boolean(s?.active));
  if (!active) return null;

  return (
    <div className="tg-live" data-ui="chat-room-stage">
      <LiveBackdrop />

      <div className="tg-live__inner">
        <div className="tg-live__head">
          <div className="tg-live__status">
            <span className="tg-live__dot" aria-hidden="true">
              <span className="tg-live__ping" />
              <span className="tg-live__core" />
            </span>
            <p className="tg-live__label">{t('tgLive')}</p>
          </div>
          <ProfileScope id="together-sync">
            <SyncBadge />
          </ProfileScope>
        </div>

        <ProfileScope id="together-live">
          <LiveCodeSection />
        </ProfileScope>

        <ProfileScope id="together-track">
          <NowShared />
        </ProfileScope>

        <ProfileScope id="together-live-controls">
          <LiveControlsSection />
        </ProfileScope>

        <ProfileScope id="together-members">
          <MemberList />
        </ProfileScope>

        <LiveLeaveFooter />
      </div>
    </div>
  );
});
