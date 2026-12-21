import { type FormEvent, memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { VoiceMemorySettingsUiView } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { AlertCircleIcon, CloseIcon, PlusIcon } from '../../ui';
import { VxBrain } from '../../voice/icons';
import { SettingsButton } from '../primitives';
import { VoiceBlock, VoicePill } from './Block';

const MemoryHeader = memo(function MemoryHeader({ mem }: { mem: VoiceMemorySettingsUiView }) {
  const t = useT();
  const tone = mem.full ? 'warn' : mem.count > 0 ? 'accent' : 'muted';
  return (
    <>
      <VoicePill tone={tone}>
        <span style={{ fontFamily: 'var(--font-mono)', fontVariantNumeric: 'tabular-nums' }}>
          {mem.count}/{mem.cap}
        </span>
      </VoicePill>
      {mem.count > 0 &&
        (mem.armed ? (
          <SettingsButton
            tone="danger"
            label={t('vsChatMemoryClearYes')}
            onClick={() => void rpc('voice.notes_clear').catch(() => {})}
          />
        ) : (
          <SettingsButton
            label={t('vsChatMemoryClear')}
            onClick={() => void rpc('voice.notes_arm').catch(() => {})}
          />
        ))}
    </>
  );
});

const MemoryList = memo(function MemoryList({ mem }: { mem: VoiceMemorySettingsUiView }) {
  const t = useT();
  const [draft, setDraft] = useState('');

  const submit = (e: FormEvent) => {
    e.preventDefault();
    const value = draft.trim();
    if (!value || mem.full) return;
    void rpc('voice.notes_add', { text: value }).catch(() => {});
    setDraft('');
  };

  return (
    <div data-ui="voice-memory">
      {mem.notes.length === 0 ? (
        <p style={{ margin: '0 0 8px', fontSize: 12, color: 'rgb(var(--ink) / 0.42)' }}>
          {t('vsChatMemoryEmpty')}
        </p>
      ) : (
        <ul className="vs-mem-list">
          {mem.notes.map((note, index) => (
            <li key={`${index}-${note}`} className="vs-mem-item">
              <span className="vs-mem-item__text">{note}</span>
              <button
                type="button"
                aria-label={t('vsChatMemoryForget')}
                title={t('vsChatMemoryForget')}
                className="vs-line__clear"
                onClick={() => void rpc('voice.notes_forget', { index }).catch(() => {})}
              >
                <CloseIcon size={12} />
              </button>
            </li>
          ))}
        </ul>
      )}

      <form onSubmit={submit} data-full={mem.full ? 'true' : 'false'} className="vs-mem-add">
        <span
          style={{
            display: 'flex',
            flexShrink: 0,
            color: mem.full ? 'rgb(251 191 36)' : 'rgb(var(--ink) / 0.34)',
          }}
        >
          {mem.full ? <AlertCircleIcon size={13} /> : <PlusIcon size={13} />}
        </span>
        <input
          value={draft}
          maxLength={mem.note_max}
          disabled={mem.full}
          onChange={(e) => setDraft(e.target.value)}
          placeholder={t(mem.full ? 'vsChatMemoryFull' : 'vsChatMemoryAdd')}
          aria-label={t('vsChatMemoryAdd')}
          className="vs-line__input"
        />
      </form>
    </div>
  );
});

export const MemoryBlock = memo(function MemoryBlock() {
  const t = useT();
  const mem = useSlice('ui.voice_settings_memory', (m) => m);
  if (!mem) return null;

  return (
    <VoiceBlock
      mark="settings-row"
      icon={<VxBrain size={14} />}
      title={t('vsChatMemory')}
      control={<MemoryHeader mem={mem} />}
    >
      <MemoryList mem={mem} />
    </VoiceBlock>
  );
});
