import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { VoiceModelId, VoiceTileUi } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { DownloadIcon, LockIcon, PlayIcon } from '../../ui';
import { useFormatBytes } from '../../voice/format';
import { VxStop } from '../../voice/icons';
import { SPEECH } from '../../voice/level';
import { VoiceAvatar } from '../../voice/VoiceAvatar';
import { voiceById } from '../../voice/voices';
import { Waveform } from '../../voice/Waveform';

const TAG_KEYS: Record<string, MessageKey> = {
  cute: 'vsTagCute',
  bright: 'vsTagBright',
  deep: 'vsTagDeep',
  warm: 'vsTagWarm',
  clear: 'vsTagClear',
};

const ModelBadge = memo(function ModelBadge({ id }: { id: VoiceModelId }) {
  const bytes = useFormatBytes();
  const base = useSlice('voice.models', (m) => m?.models.find((item) => item.id === id) ?? null);
  const prog = useSlice(`voice_model:${id}`, (p) => p);

  const state = prog?.state ?? base?.state;
  if (!base || !state || state === 'ready') return null;

  const total = (prog?.total || base.size) ?? 0;
  const done = prog?.done ?? base.done ?? 0;
  const pct = total > 0 ? Math.min(100, Math.round((done / total) * 100)) : 0;

  return (
    <span data-ui="voice-tile-model" data-state={state} className="vs-vtile__model">
      <DownloadIcon size={9} />
      {state === 'downloading' ? `${pct}%` : bytes(total)}
    </span>
  );
});

export const VoiceTile = memo(function VoiceTile({
  tile,
  selected,
  locked = false,
  onSelect,
}: {
  tile: VoiceTileUi;
  selected: boolean;
  locked?: boolean;
  onSelect?: () => void;
}) {
  const t = useT();
  const voice = voiceById(tile.id);
  const name = t(voice.nameKey);
  const speaking = useSlice('voice.preview', (p) => p?.playing === tile.id);

  return (
    <div className="vs-vtile">
      <button
        type="button"
        role="radio"
        aria-checked={selected}
        disabled={locked}
        onClick={onSelect}
        className="vs-vtile__btn"
      >
        {speaking && <span aria-hidden="true" className="vs-vtile__ring" />}
        <VoiceAvatar voice={voice} size={58} speaking={speaking} />
        <div style={{ minWidth: 0 }}>
          <span className="vs-vtile__name">
            <span>{name}</span>
            {locked && <LockIcon size={11} />}
          </span>
          {speaking ? (
            <span
              style={{
                display: 'flex',
                height: 17,
                marginTop: 6,
                alignItems: 'center',
                justifyContent: 'center',
              }}
            >
              <Waveform width={72} height={14} input={SPEECH} />
            </span>
          ) : (
            <span className="vs-vtile__tags">
              {tile.langs.map((lang) => (
                <span key={lang} className="vs-vtile__lang">
                  {lang}
                </span>
              ))}
              {tile.tags.map((tag) => (
                <span key={tag} className="vs-vtile__tag">
                  {TAG_KEYS[tag] ? t(TAG_KEYS[tag]) : tag}
                </span>
              ))}
              {!tile.served && <ModelBadge id={tile.model} />}
            </span>
          )}
        </div>
      </button>

      <button
        type="button"
        onClick={(e) => {
          e.stopPropagation();
          void rpc('ui.voice_toggle_preview', { voice: tile.id }).catch(() => {});
        }}
        aria-label={speaking ? t('vsVoiceStopPreview') : t('vsVoicePreview', { name })}
        title={speaking ? t('vsVoiceStopPreview') : t('vsVoicePreview', { name })}
        className={speaking ? 'vs-vtile__preview is-on' : 'vs-vtile__preview'}
      >
        {speaking ? <VxStop size={10} /> : <PlayIcon size={12} />}
      </button>
    </div>
  );
});
