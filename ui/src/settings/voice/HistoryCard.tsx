import { memo, type ReactNode, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type {
  VoiceHistoryReplyUi,
  VoiceHistoryRowUi,
  VoiceRowResult,
  VoiceSource,
} from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { CheckIcon, CloseIcon, InfoCircleIcon, KeyboardIcon, MessageCircleIcon } from '../../ui';
import { chatFailureKey, toolLabelKey } from '../../voice/format';
import { VxMic, VxSearchX, VxUndo, VxWand } from '../../voice/icons';
import { intentIcon, markIcon } from '../../voice/intentIcon';
import { VoiceAvatar } from '../../voice/VoiceAvatar';
import { voiceById } from '../../voice/voices';
import { SettingsButton, SettingsCard } from '../primitives';
import { VoiceEmpty } from './Block';
import { HeadsetIcon, HistoryIcon } from './voiceIcons';

function clockTime(at: number, lang: string): string {
  try {
    return new Intl.DateTimeFormat(lang, { hour: '2-digit', minute: '2-digit' }).format(
      new Date(at),
    );
  } catch {
    return new Date(at).toLocaleTimeString();
  }
}

function sourceIcon(source: VoiceSource): ReactNode {
  if (source === 'typed') return <KeyboardIcon size={13} />;
  if (source === 'headset') return <HeadsetIcon size={13} />;
  if (source === 'wake') return <VxWand size={13} />;
  return <VxMic size={13} />;
}

function ResultMark({ result }: { result: VoiceRowResult }) {
  if (result === 'done') {
    return (
      <span style={{ display: 'flex', color: 'rgb(var(--ok))' }}>
        <CheckIcon size={14} />
      </span>
    );
  }
  if (result === 'not_found') {
    return (
      <span style={{ display: 'flex', color: 'rgb(var(--ink) / 0.4)' }}>
        <VxSearchX size={14} />
      </span>
    );
  }
  if (result === 'asked') {
    return (
      <span style={{ display: 'flex', color: 'var(--color-accent)' }}>
        <InfoCircleIcon size={14} />
      </span>
    );
  }
  if (result === 'replied') {
    return (
      <span style={{ display: 'flex', color: 'var(--color-accent)' }}>
        <MessageCircleIcon size={14} />
      </span>
    );
  }
  return (
    <span style={{ display: 'flex', color: 'rgb(var(--bad))' }}>
      <CloseIcon size={14} />
    </span>
  );
}

const HistoryReply = memo(function HistoryReply({ reply }: { reply: VoiceHistoryReplyUi }) {
  const t = useT();
  const voice = voiceById(reply.voice);

  return (
    <div data-ui="voice-history-reply" className="vs-hist-reply">
      <VoiceAvatar voice={voice} size={22} />
      <div className="vs-hist-reply__bubble">
        <p className="vs-hist-reply__who">{t(voice.nameKey)}</p>
        {reply.text && <p className="vs-hist-reply__text">{reply.text}</p>}
        {reply.marks.length > 0 && (
          <div className="vs-hist-reply__marks">
            {reply.marks.map((mark, i) => {
              const label = mark.text || (mark.tool ? t(toolLabelKey(mark.tool)) : mark.raw_tool);
              return (
                <span
                  key={`${mark.raw_tool}-${i}`}
                  role="img"
                  aria-label={label}
                  title={label}
                  data-ok={mark.ok ? 'true' : 'false'}
                  className="vs-mark"
                >
                  {markIcon(mark, 11)}
                  {reply.show_labels && <span className="vs-mark__label">{label}</span>}
                </span>
              );
            })}
          </div>
        )}
        {reply.failure && (
          <p className="vs-hist-reply__text" style={{ color: 'rgb(var(--ink) / 0.45)' }}>
            {t(chatFailureKey(reply.failure))}
          </p>
        )}
      </div>
    </div>
  );
});

const HistoryRow = memo(function HistoryRow({
  row,
  lang,
}: {
  row: VoiceHistoryRowUi;
  lang: string;
}) {
  const t = useT();
  return (
    <div data-ui="voice-history-row" className="vs-hist-row">
      <div className="vs-hist-row__main">
        <span className="vs-hist-row__src">{sourceIcon(row.source)}</span>
        <div className="vs-hist-row__body">
          <p className="vs-hist-row__heard">{t('vxQuote', { text: row.heard })}</p>
          {row.reply ? (
            <p className="vs-hist-row__sub">
              <span className="vs-hist-row__time">{clockTime(row.at, lang)}</span>
            </p>
          ) : (
            <p className="vs-hist-row__sub">
              {row.intents.length > 0 && (
                <span className="vs-hist-row__intents">
                  {row.intents.slice(0, 3).map((intent, i) => (
                    <span key={`${intent}-${i}`}>{intentIcon(intent, 11)}</span>
                  ))}
                </span>
              )}
              <span className="set-truncate">{row.label}</span>
              <span className="vs-hist-row__time">· {clockTime(row.at, lang)}</span>
            </p>
          )}
        </div>
        <ResultMark result={row.result} />
        {row.undoable && (
          <SettingsButton
            tone="quiet"
            icon={<VxUndo size={11} />}
            label={t('vxHudUndo')}
            onClick={() => void rpc('voice.undo', { id: row.id }).catch(() => {})}
          />
        )}
      </div>
      {row.reply && <HistoryReply reply={row.reply} />}
    </div>
  );
});

export const HistoryCard = memo(function HistoryCard() {
  const t = useT();
  const lang = useLang();
  const data = useSlice('ui.voice_settings_history', (h) => h);
  const [expanded, setExpanded] = useState(false);

  if (!data) return null;
  const shown = expanded ? data.rows : data.rows.slice(0, data.shown_default);

  return (
    <SettingsCard
      title={t('vsHistTitle')}
      icon={<HistoryIcon size={17} />}
      action={
        data.rows.length > 0 ? (
          <SettingsButton
            tone="quiet"
            label={t('vsHistClear')}
            onClick={() => void rpc('voice.history_clear').catch(() => {})}
          />
        ) : undefined
      }
    >
      {data.rows.length === 0 ? (
        <VoiceEmpty
          icon={<HistoryIcon size={22} />}
          text={t('vsHistEmpty')}
          action={
            data.can_talk ? (
              <SettingsButton
                tone="accent"
                icon={<VxMic size={13} />}
                label={t('vsHistTry')}
                onClick={() => void rpc('ui.voice_toggle_mic', { source: 'hud' }).catch(() => {})}
              />
            ) : undefined
          }
        />
      ) : (
        <>
          <div>
            {shown.map((row) => (
              <HistoryRow key={row.id} row={row} lang={lang} />
            ))}
          </div>
          {data.rows.length > data.shown_default && (
            <button
              type="button"
              className="vs-hist-more"
              onClick={() => setExpanded((prev) => !prev)}
            >
              {expanded
                ? t('vsHistLess')
                : t('vsHistMore', { count: data.rows.length - data.shown_default })}
            </button>
          )}
        </>
      )}
    </SettingsCard>
  );
});
