import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatGateNoteView } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { StarCta, StarMomentCard } from '../../star-moments/StarParts';
import { ImageIcon, LockIcon, PauseIcon, ShieldAlertIcon } from '../../ui';

function PreviewAlbum({ caption }: { caption: string }) {
  return (
    <div aria-hidden="true" className="ch-star-prev__scene ch-star-prev__album">
      <span className="ch-star-prev__tile ch-star-prev__tile--a" />
      <span className="ch-star-prev__tile ch-star-prev__tile--b" />
      <span className="ch-star-prev__tile ch-star-prev__tile--c" />
      <span className="ch-star-prev__cap">{caption}</span>
    </div>
  );
}

function PreviewQuota({ unit }: { unit: string }) {
  return (
    <div aria-hidden="true" className="ch-star-prev__scene ch-star-prev__quota">
      <svg width="36" height="36" viewBox="0 0 36 36">
        <circle
          cx="18"
          cy="18"
          r="14"
          fill="none"
          stroke="rgb(var(--ink) / 0.14)"
          strokeWidth="3"
        />
        <circle
          cx="18"
          cy="18"
          r="14"
          fill="none"
          stroke="var(--color-accent)"
          strokeWidth="3"
          strokeLinecap="round"
          strokeDasharray="62 88"
          transform="rotate(-90 18 18)"
        />
      </svg>
      <span className="ch-star-prev__unit">{unit}</span>
    </div>
  );
}

function PreviewCovers() {
  return (
    <div aria-hidden="true" className="ch-star-prev__scene ch-star-prev__covers">
      <span className="ch-star-prev__card ch-star-prev__card--back" />
      <span className="ch-star-prev__card ch-star-prev__card--front" />
    </div>
  );
}

function StarPreviewBody({ onClose }: { onClose: () => void }) {
  const t = useT();
  const os = useSlice('ui.chat_shell', (s) => s?.os ?? 'linux');
  const shortcut = os === 'macos' ? 'Cmd+U' : 'Ctrl+U';

  return (
    <div data-ui="chat-star-preview" className="ch-star-prev">
      <div className="ch-star-prev__head">
        <ImageIcon size={16} />
        <h3 className="ch-star-prev__title">{t('chMedPrevTitle')}</h3>
      </div>
      <div className="ch-star-prev__grid">
        <div className="ch-star-prev__item">
          <PreviewAlbum caption={t('chMedPrevCaption')} />
          <div className="ch-star-prev__copy">
            <strong>{t('chMedPrevAlbum')}</strong>
            <span>{t('chMedPrevAlbumHint', { key: shortcut })}</span>
          </div>
        </div>
        <div className="ch-star-prev__item">
          <PreviewQuota unit={t('chStoQuotaUnit')} />
          <div className="ch-star-prev__copy">
            <strong>{t('chMedPrevQuota')}</strong>
            <span>{t('chMedPrevQuotaHint')}</span>
          </div>
        </div>
        <div className="ch-star-prev__item">
          <PreviewCovers />
          <div className="ch-star-prev__copy">
            <strong>{t('chMedPrevCovers')}</strong>
            <span>{t('chMedPrevCoversHint')}</span>
          </div>
        </div>
      </div>
      <div className="ch-star-prev__cta">
        <StarCta onOpen={onClose} />
      </div>
    </div>
  );
}

function GateBody({ note, onClose }: { note: ChatGateNoteView; onClose: () => void }) {
  const t = useT();
  if (note.gate === 'locked') {
    return <StarPreviewBody onClose={onClose} />;
  }
  if (note.gate === 'room_host') {
    return (
      <div data-ui="chat-gate-note" className="ch-gate-note">
        <div className="ch-gate-note__head">
          <LockIcon size={16} />
          <h3>{t('chMedGateRoomHostTitle')}</h3>
        </div>
        <p>{note.room_host ? t('chMedGateRoomHostSelf') : t('chMedGateRoomHostDesc')}</p>
        {note.room_host && (
          <div className="ch-gate-note__cta">
            <StarCta size="sm" onOpen={onClose} />
          </div>
        )}
      </div>
    );
  }
  if (note.gate === 'paused') {
    return (
      <div data-ui="chat-gate-note" className="ch-gate-note">
        <div className="ch-gate-note__head">
          <PauseIcon size={15} />
          <h3>{t('chMedGatePausedTitle')}</h3>
        </div>
        <p>{t('chMedGatePausedDesc')}</p>
      </div>
    );
  }
  if (note.gate === 'room_mods') {
    return (
      <div data-ui="chat-gate-note" className="ch-gate-note">
        <div className="ch-gate-note__head">
          <ShieldAlertIcon size={16} />
          <h3>{t('chMedGateRoomModsTitle')}</h3>
        </div>
        <p>{t('chMedGateRoomModsDesc')}</p>
      </div>
    );
  }
  return (
    <div data-ui="chat-gate-note" className="ch-gate-note">
      <div className="ch-gate-note__head">
        <LockIcon size={16} />
        <h3>{t('chMedGateRoomOffTitle')}</h3>
      </div>
      <p>{note.room_host ? t('chMedGateRoomOffSelf') : t('chMedGateRoomOffDesc')}</p>
    </div>
  );
}

export const GateNoteHost = memo(function GateNoteHost() {
  const note = useSlice('ui.chat_media_overlays', (o) => o?.gate_note ?? null);
  if (!note) return null;

  const close = () => void rpc('ui.chat_gate_close').catch(() => {});

  return (
    <StarMomentCard onClose={close}>
      <GateBody note={note} onClose={close} />
    </StarMomentCard>
  );
});
