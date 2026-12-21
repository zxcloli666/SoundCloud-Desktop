import { memo } from 'react';
import { rpc } from '../../core';
import type {
  VoiceGpuBackend,
  VoiceModelFit,
  VoiceModelId,
  VoiceModelState,
  VoiceModeSettingsUiView,
} from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { CheckIcon, CloseIcon, DownloadIcon, useFormatBytes } from '../../ui';
import { SettingsButton } from '../primitives';
import { VoicePill } from './Block';
import { CpuIcon } from './voiceIcons';

const QWEN_NAME_KEYS: Record<string, MessageKey> = {
  '2b': 'vsModeQwenName2b',
  '4b': 'vsModeQwenName4b',
  '9b': 'vsModeQwenName9b',
  '27b': 'vsModeQwenName27b',
};

const QWEN_TIER_KEYS: Record<string, MessageKey> = {
  '2b': 'vsModeQwenTier2b',
  '4b': 'vsModeQwenTier4b',
  '9b': 'vsModeQwenTier9b',
  '27b': 'vsModeQwenTier27b',
};

const QWEN_EX_KEYS: Record<string, MessageKey> = {
  '2b': 'vsModeQwenEx2b',
  '4b': 'vsModeQwenEx4b',
  '9b': 'vsModeQwenEx9b',
  '27b': 'vsModeQwenEx27b',
};

const FIT_KEYS: Record<
  VoiceModelFit,
  { key: MessageKey; tone: 'ok' | 'accent' | 'warn' | 'muted' }
> = {
  ideal: { key: 'vsModeFitIdeal', tone: 'ok' },
  fits: { key: 'vsModeFitFits', tone: 'accent' },
  tight: { key: 'vsModeFitTight', tone: 'warn' },
  cpu_only: { key: 'vsModeFitCpu', tone: 'muted' },
};

const BACKEND_NAMES: Record<VoiceGpuBackend, string> = {
  metal: 'Metal',
  cuda: 'CUDA',
  vulkan: 'Vulkan',
  cpu: 'CPU',
};

const QualityBars = memo(function QualityBars({ level }: { level: number }) {
  return (
    <span className="vs-qual-bars" aria-hidden="true">
      {[1, 2, 3, 4, 5].map((step) => (
        <span
          key={step}
          className={step <= level ? 'vs-qual-bars__bar is-on' : 'vs-qual-bars__bar'}
          style={{ height: 4 + step * 1.4 }}
        />
      ))}
    </span>
  );
});

const QwenRow = memo(function QwenRow({
  id,
  tier,
  sizeBytes,
  doneBytes,
  quality,
  fit,
  recommended,
  selected,
  state,
}: {
  id: VoiceModelId;
  tier: string;
  sizeBytes: number;
  doneBytes: number;
  quality: number;
  fit: VoiceModelFit;
  recommended: boolean;
  selected: boolean;
  state: VoiceModelState;
}) {
  const t = useT();
  const bytes = useFormatBytes();
  const fitMeta = FIT_KEYS[fit];
  const pct = sizeBytes > 0 ? Math.min(100, Math.round((doneBytes / sizeBytes) * 100)) : 0;
  const nameKey = QWEN_NAME_KEYS[tier] ?? 'vsModeQwenName4b';
  const tierKey = QWEN_TIER_KEYS[tier] ?? 'vsModeQwenTier4b';
  const exKey = QWEN_EX_KEYS[tier] ?? 'vsModeQwenEx4b';

  return (
    <div className="vs-qwen-item" data-selected={selected ? 'true' : 'false'}>
      <button
        type="button"
        role="radio"
        aria-checked={selected}
        data-ui={`voice-qwen-${id}`}
        className="vs-qwen-item__pick"
        onClick={() => void rpc('ui.voice_select_qwen', { id }).catch(() => {})}
      >
        <div className="vs-qwen-item__top">
          <span className="vs-qwen-item__radio" aria-hidden="true" />
          <span className="vs-qwen-item__name">{t(nameKey)}</span>
          <span className="vs-qwen-item__size">{bytes(sizeBytes)}</span>
          {recommended && <VoicePill tone="accent">{t('vsModeRecommended')}</VoicePill>}
          <VoicePill tone={fitMeta.tone}>{t(fitMeta.key)}</VoicePill>
        </div>

        <div className="vs-qwen-item__qual">
          <QualityBars level={quality} />
          <span>{t(tierKey)}</span>
        </div>

        <p className="vs-qwen-item__ex">{t(exKey)}</p>

        {(state === 'downloading' || state === 'partial') && (
          <div className="vs-prog-row" style={{ marginTop: 4 }}>
            <span className="vs-prog-track">
              <span
                className={state === 'partial' ? 'vs-prog-fill is-partial' : 'vs-prog-fill'}
                style={{ transform: `scaleX(${pct / 100})` }}
              />
            </span>
            <span className="vs-prog-num">
              {pct}% · {bytes(doneBytes)} / {bytes(sizeBytes)}
            </span>
          </div>
        )}
      </button>

      <div className="vs-qwen-item__actions">
        {state === 'ready' && (
          <VoicePill tone="ok">
            <CheckIcon size={11} />
            {t('vsModeQwenReady')}
          </VoicePill>
        )}
        {state === 'downloading' && (
          <button
            type="button"
            className="vs-model__del"
            aria-label={t('vsModelsCancel', { name: t(nameKey) })}
            onClick={() => void rpc('voice.model_cancel', { id }).catch(() => {})}
          >
            <CloseIcon size={13} />
          </button>
        )}
        {(state === 'missing' || state === 'partial' || state === 'corrupt') && (
          <SettingsButton
            tone={selected ? 'accent' : 'default'}
            icon={<DownloadIcon size={12} />}
            label={state === 'partial' ? t('vsModelsResume') : t('vsModeQwenDownload')}
            onClick={() => void rpc('voice.model_download', { id }).catch(() => {})}
          />
        )}
      </div>
    </div>
  );
});

export const QwenPanel = memo(function QwenPanel({ data }: { data: VoiceModeSettingsUiView }) {
  const t = useT();
  const bytes = useFormatBytes();
  const hw = data.hardware;
  const backend = BACKEND_NAMES[hw.backend];

  const hwLine =
    hw.backend === 'cpu'
      ? t('vsModeHwCpu', { ram: bytes(hw.ram_bytes) })
      : hw.unified_memory
        ? t('vsModeHwUnified', {
            gpu: hw.gpu_name ?? 'Apple Silicon',
            ram: bytes(hw.ram_bytes),
            backend,
          })
        : t('vsModeHwDiscrete', {
            gpu: hw.gpu_name ?? 'GPU',
            vram: bytes(hw.vram_bytes),
            backend,
          });

  return (
    <div data-ui="settings-row" style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      <span className="vs-sr">{t('vsModeCustomQwen')}</span>
      <div className="vs-hw-banner">
        <span className="vs-mode-note__icon">
          <CpuIcon size={15} />
        </span>
        <span className="vs-hw-banner__text">{hwLine}</span>
        {data.llama_running ? (
          <VoicePill tone="ok">{t('vsModeLlamaRunning')}</VoicePill>
        ) : data.llama_engine_available ? (
          <VoicePill tone="muted">{t('vsModeLlamaOnDemand')}</VoicePill>
        ) : (
          <VoicePill tone="warn">{t('vsModeLlamaMissing')}</VoicePill>
        )}
      </div>

      <div role="radiogroup" aria-label={t('vsModeCustomQwen')} className="vs-qwen-list">
        {data.qwen_models.map((item) => (
          <QwenRow
            key={item.id}
            id={item.id}
            tier={item.tier}
            sizeBytes={item.size_bytes}
            doneBytes={item.done_bytes}
            quality={item.quality}
            fit={item.fit}
            recommended={item.recommended}
            selected={item.selected}
            state={item.state}
          />
        ))}
      </div>
    </div>
  );
});
