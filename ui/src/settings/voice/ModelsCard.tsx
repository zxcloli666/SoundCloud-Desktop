import { memo, type ReactNode, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { VoiceModelId, VoiceModelInfo } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import {
  AudioLinesIcon,
  CheckIcon,
  CloseIcon,
  DownloadIcon,
  TrashIcon,
  useFormatBytes,
} from '../../ui';
import { VxBrain, VxDrive, VxEar } from '../../voice/icons';
import { VOICES } from '../../voice/voices';
import { SettingsButton, SettingsCard } from '../primitives';
import { VoiceEmpty, VoicePill } from './Block';
import { ChevronDownIcon, CpuIcon, LanguagesIcon, RotateCcwIcon, SpeakerIcon } from './voiceIcons';

const EMPTY_MODELS: VoiceModelInfo[] = [];

const KIND_KEYS: Record<string, MessageKey> = {
  vad: 'vsModelsKindVad',
  asr: 'vsModelsKindAsr',
  tts: 'vsModelsKindTts',
  wake: 'vsModelsKindWake',
  g2p: 'vsModelsKindG2p',
  llm: 'vsModelsKindLlm',
  engine: 'vsModelsKindEngine',
};

function kindIcon(kind: string): ReactNode {
  if (kind === 'asr') return <VxEar size={16} />;
  if (kind === 'vad') return <AudioLinesIcon size={16} />;
  if (kind === 'tts') return <SpeakerIcon size={16} />;
  if (kind === 'llm') return <VxBrain size={16} />;
  if (kind === 'engine') return <CpuIcon size={16} />;
  return <LanguagesIcon size={16} />;
}

function modelLabel(
  model: VoiceModelInfo,
  t: (key: MessageKey, vars?: Record<string, string | number>) => string,
): string {
  if (model.id === 'qwen-loli') {
    return t('vsModelsVoice', { name: t(VOICES.loli.nameKey) });
  }
  if (model.id === 'qwen-moriarty') {
    return t('vsModelsVoice', { name: t(VOICES.moriarty.nameKey) });
  }
  if (model.id === 'qwen-codec') return t('vsModelsNameQwenCodec');
  if (model.id === 'qwen-llm-2b') return t('vsModeQwenName2b');
  if (model.id === 'qwen-llm-4b') return t('vsModeQwenName4b');
  if (model.id === 'qwen-llm-9b') return t('vsModeQwenName9b');
  if (model.id === 'qwen-llm-27b') return t('vsModeQwenName27b');
  if (
    model.id === 'sherpa-onnx-nemo-transducer-giga-am-v3-russian-2025-12-16' ||
    model.id === 'sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8'
  ) {
    return t('vsModelsNameAccurate');
  }
  const kindKey = KIND_KEYS[model.kind];
  return kindKey ? t(kindKey) : model.id;
}

const ModelsHeaderAction = memo(function ModelsHeaderAction({
  open,
  onToggle,
}: {
  open: boolean;
  onToggle: () => void;
}) {
  const t = useT();
  const bytes = useFormatBytes();
  const summary = useSlice('ui.voice_models_summary', (s) => s);

  return (
    <span style={{ display: 'inline-flex', alignItems: 'center', gap: 8 }}>
      {summary && (
        <span className="vs-prog-num">{t('vsModelsOnDisk', { size: bytes(summary.on_disk) })}</span>
      )}
      {summary && summary.missing > 0 && !summary.downloading && (
        <SettingsButton
          tone="accent"
          icon={<DownloadIcon size={13} />}
          label={t('vsModelsGetAll', { size: bytes(summary.missing_bytes) })}
          onClick={() => void rpc('ui.voice_download_missing').catch(() => {})}
        />
      )}
      <SettingsButton
        icon={
          <span
            className="vs-models-toggle"
            style={{
              transform: open ? 'rotate(180deg)' : undefined,
              transition: 'transform 160ms',
            }}
          >
            <ChevronDownIcon size={13} />
          </span>
        }
        label={t(open ? 'vsModelsHide' : 'vsModelsShow')}
        onClick={onToggle}
      />
    </span>
  );
});

const ModelRow = memo(function ModelRow({ model }: { model: VoiceModelInfo }) {
  const t = useT();
  const bytes = useFormatBytes();
  const prog = useSlice(`voice_model:${model.id as VoiceModelId}`, (p) => p);

  const state = prog?.state ?? model.state;
  const total = (prog?.total || model.size) ?? 0;
  const done = prog?.done ?? model.done ?? 0;
  const pct = total > 0 ? Math.min(100, Math.round((done / total) * 100)) : 0;
  const name = modelLabel(model, t);
  const lang = model.language && model.language !== 'any' ? model.language.toUpperCase() : null;
  const license = model.license.toLowerCase() === 'own' ? t('vsModelsOwn') : model.license;

  return (
    <div data-ui="voice-model" data-state={state} className="vs-model">
      <span className="vs-model__icon">{kindIcon(model.kind)}</span>
      <div className="vs-model__body">
        <div className="vs-model__top">
          <span className="vs-model__name">{name}</span>
          {lang && <span className="vs-vtile__lang">{lang}</span>}
          {!model.needed && <VoicePill>{t('vsModelsOptional')}</VoicePill>}
        </div>

        {state === 'downloading' || state === 'partial' ? (
          <div className="vs-prog-row" style={{ marginTop: 6 }}>
            <span className="vs-prog-track">
              <span
                className={state === 'partial' ? 'vs-prog-fill is-partial' : 'vs-prog-fill'}
                style={{ transform: `scaleX(${pct / 100})` }}
              />
            </span>
            <span className="vs-prog-num">
              {bytes(done)} / {bytes(total)}
            </span>
          </div>
        ) : (
          <p className="vs-model__meta">
            {bytes(total)}
            {license ? ` · ${license}` : ''}
          </p>
        )}
      </div>

      <div className="vs-model__actions">
        {state === 'ready' && (
          <>
            <span style={{ display: 'flex', color: 'rgb(var(--ok))' }}>
              <CheckIcon size={15} />
            </span>
            <button
              type="button"
              className="vs-model__del"
              aria-label={t('vsModelsDelete', { name })}
              title={t('vsModelsDelete', { name })}
              onClick={() => void rpc('voice.model_delete', { id: model.id }).catch(() => {})}
            >
              <TrashIcon size={14} />
            </button>
          </>
        )}

        {state === 'downloading' && (
          <>
            <span className="vs-model__pct">{pct}%</span>
            <button
              type="button"
              className="vs-model__del"
              aria-label={t('vsModelsCancel', { name })}
              title={t('vsModelsCancel', { name })}
              onClick={() => void rpc('voice.model_cancel', { id: model.id }).catch(() => {})}
            >
              <CloseIcon size={13} />
            </button>
          </>
        )}

        {state === 'missing' && (
          <button
            type="button"
            className="vs-model__get"
            aria-label={t('vsModelsGet', { name })}
            title={t('vsModelsGet', { name })}
            onClick={() => void rpc('voice.model_download', { id: model.id }).catch(() => {})}
          >
            <DownloadIcon size={14} />
          </button>
        )}

        {state === 'partial' && (
          <SettingsButton
            icon={<DownloadIcon size={13} />}
            label={t('vsModelsResume')}
            onClick={() => void rpc('voice.model_download', { id: model.id }).catch(() => {})}
          />
        )}

        {state === 'corrupt' && (
          <SettingsButton
            tone="danger"
            icon={<RotateCcwIcon size={12} />}
            label={t('vsModelsRepair')}
            onClick={() => void rpc('voice.model_download', { id: model.id }).catch(() => {})}
          />
        )}
      </div>
    </div>
  );
});

export const ModelsCard = memo(function ModelsCard() {
  const t = useT();
  const models = useSlice('voice.models', (m) => m?.models ?? EMPTY_MODELS);
  const active = useSlice('ui.voice_models_summary', (s) => Boolean(s?.downloading || s?.broken));
  const [userOpen, setUserOpen] = useState<boolean | null>(null);
  const open = userOpen ?? active;

  return (
    <SettingsCard
      title={t('vsModelsTitle')}
      icon={<VxDrive size={17} />}
      action={<ModelsHeaderAction open={open} onToggle={() => setUserOpen(!open)} />}
    >
      {open ? (
        models.length === 0 ? (
          <VoiceEmpty icon={<VxDrive size={22} />} text={t('vsModelsNone')} />
        ) : (
          <div>
            {models.map((model) => (
              <ModelRow key={model.id} model={model} />
            ))}
          </div>
        )
      ) : null}
    </SettingsCard>
  );
});
