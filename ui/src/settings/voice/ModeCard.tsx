import { memo, type ReactNode } from 'react';
import { rpc, useSlice } from '../../core';
import type { VoiceLlmSource, VoiceMode } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { Switch, useFormatBytes } from '../../ui';
import { VxBrain, VxEar } from '../../voice/icons';
import { SettingsCard, SettingsSegmented } from '../primitives';
import { VoiceBlock, VoicePill } from './Block';
import { EndpointPanel } from './EndpointPanel';
import { QwenPanel } from './QwenPanel';
import {
  CloudIcon,
  CpuIcon,
  LaptopIcon,
  ShieldCheckIcon,
  SlidersSparkIcon,
  SpeakerIcon,
} from './voiceIcons';

const MODE_META: Record<VoiceMode, { title: MessageKey; desc: MessageKey; icon: ReactNode }> = {
  server: {
    title: 'vsModeServer',
    desc: 'vsModeServerDesc',
    icon: <CloudIcon size={15} />,
  },
  hybrid: {
    title: 'vsModeHybrid',
    desc: 'vsModeHybridDesc',
    icon: <VxEar size={15} />,
  },
  pc: {
    title: 'vsModePc',
    desc: 'vsModePcDesc',
    icon: <LaptopIcon size={15} />,
  },
  custom: {
    title: 'vsModeCustom',
    desc: 'vsModeCustomDesc',
    icon: <CpuIcon size={15} />,
  },
};

function llmWhereKey(source: string): { key: MessageKey; local: boolean } {
  switch (source) {
    case 'local_qwen':
      return { key: 'vsModeWhereQwen', local: true };
    case 'endpoint':
      return { key: 'vsModeWhereEndpoint', local: true };
    case 'offline':
      return { key: 'vsModeWhereOffline', local: true };
    case 'server':
      return { key: 'vsModeWhereServer', local: false };
    default:
      return { key: 'vsModeWhereOurApi', local: false };
  }
}

const ModeTile = memo(function ModeTile({
  mode,
  selected,
  diskBytes,
  sttLocal,
  llmSource,
  ttsLocal,
}: {
  mode: VoiceMode;
  selected: boolean;
  diskBytes: number;
  sttLocal: boolean;
  llmSource: string;
  ttsLocal: boolean;
}) {
  const t = useT();
  const bytes = useFormatBytes();
  const meta = MODE_META[mode];
  const llmLabel =
    mode === 'pc' && llmSource === 'server'
      ? { key: 'vsModeWhereOurApi' as MessageKey, local: false }
      : llmWhereKey(llmSource);

  return (
    <button
      type="button"
      role="radio"
      aria-checked={selected}
      data-ui={`voice-mode-${mode}`}
      className="vs-mode-tile"
      onClick={() => void rpc('ui.voice_set_mode', { mode }).catch(() => {})}
    >
      <div className="vs-mode-tile__head">
        <span className="vs-mode-tile__icon">{meta.icon}</span>
        <span className="vs-mode-tile__title">{t(meta.title)}</span>
        <span className={diskBytes === 0 ? 'vs-mode-tile__size is-zero' : 'vs-mode-tile__size'}>
          {diskBytes === 0 ? t('vsModeZeroDisk') : bytes(diskBytes)}
        </span>
      </div>

      <p className="vs-mode-tile__desc">{t(meta.desc)}</p>

      <div className="vs-mode-pipe">
        <span className={sttLocal ? 'vs-mode-pipe__chip is-local' : 'vs-mode-pipe__chip'}>
          <VxEar size={11} />
          {t(sttLocal ? 'vsModeWherePc' : 'vsModeWhereServer')}
        </span>
        <span className={llmLabel.local ? 'vs-mode-pipe__chip is-local' : 'vs-mode-pipe__chip'}>
          <VxBrain size={11} />
          {t(llmLabel.key)}
        </span>
        <span className={ttsLocal ? 'vs-mode-pipe__chip is-local' : 'vs-mode-pipe__chip'}>
          <SpeakerIcon size={11} />
          {t(ttsLocal ? 'vsModeWherePc' : 'vsModeWhereServer')}
        </span>
      </div>
    </button>
  );
});

export const ModeCard = memo(function ModeCard() {
  const t = useT();
  const bytes = useFormatBytes();
  const data = useSlice('ui.voice_mode', (v) => v);
  if (!data) return null;

  const activeOption = data.options.find((o) => o.selected);
  const headerBadge = activeOption ? (
    <VoicePill tone={activeOption.disk_bytes === 0 ? 'ok' : 'muted'}>
      {activeOption.disk_bytes === 0 ? t('vsModeZeroDisk') : bytes(activeOption.disk_bytes)}
    </VoicePill>
  ) : undefined;

  return (
    <div id="voice-mode-card">
      <SettingsCard
        title={t('vsModeTitle')}
        icon={<SlidersSparkIcon size={17} />}
        action={headerBadge}
      >
        <div role="radiogroup" aria-label={t('vsModeTitle')} className="vs-mode-grid">
          {data.options.map((option) => (
            <ModeTile
              key={option.mode}
              mode={option.mode}
              selected={option.selected}
              diskBytes={option.disk_bytes}
              sttLocal={option.stt_local}
              llmSource={option.llm_source}
              ttsLocal={option.tts_local}
            />
          ))}
        </div>

        <div className="vs-mode-panel">
          {data.mode === 'server' && (
            <div className="vs-mode-note">
              <span className="vs-mode-note__icon">
                <CloudIcon size={15} />
              </span>
              <span>{t('vsModeServerHint')}</span>
            </div>
          )}

          {data.mode === 'hybrid' && (
            <div className="vs-mode-note">
              <span className="vs-mode-note__icon">
                <VxEar size={15} />
              </span>
              <span>{t('vsModeHybridHint')}</span>
            </div>
          )}

          {data.mode === 'pc' && (
            <VoiceBlock
              mark="settings-row"
              icon={<ShieldCheckIcon size={14} />}
              title={t('vsChatToggle')}
              desc={t('vsChatToggleDesc')}
              control={
                <Switch
                  checked={data.pc_llm_enabled}
                  label={t('vsChatToggle')}
                  onChange={(llm) => void rpc('voice.patch', { llm }).catch(() => {})}
                />
              }
            />
          )}

          {data.mode === 'custom' && (
            <>
              <div style={{ maxWidth: 360 }}>
                <SettingsSegmented<VoiceLlmSource>
                  value={data.custom_source}
                  options={[
                    { id: 'local_qwen', label: t('vsModeCustomQwen') },
                    { id: 'endpoint', label: t('vsModeCustomEndpoint') },
                  ]}
                  onChange={(source) =>
                    void rpc('ui.voice_set_llm_source', { source }).catch(() => {})
                  }
                />
              </div>

              {data.custom_source === 'local_qwen' ? (
                <QwenPanel data={data} />
              ) : (
                <EndpointPanel data={data} />
              )}
            </>
          )}
        </div>
      </SettingsCard>
    </div>
  );
});
