import { memo, useEffect, useRef, useState } from 'react';
import { rpc } from '../../core';
import type {
  VoiceEndpointCompat,
  VoiceEndpointTestResult,
  VoiceModeSettingsUiView,
} from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CheckIcon, LoaderIcon, SyncIcon } from '../../ui';
import { SettingsButton, SettingsSegmented } from '../primitives';
import { ShieldCheckIcon } from './voiceIcons';

type Preset = {
  id: string;
  label: string;
  compat: VoiceEndpointCompat;
  baseUrl: string;
  model: string;
};

const PRESETS: ReadonlyArray<Preset> = [
  {
    id: 'ollama',
    label: 'Ollama',
    compat: 'openai',
    baseUrl: 'http://127.0.0.1:11434/v1',
    model: 'qwen3.5:4b',
  },
  {
    id: 'lmstudio',
    label: 'LM Studio',
    compat: 'openai',
    baseUrl: 'http://127.0.0.1:1234/v1',
    model: '',
  },
  {
    id: 'openrouter',
    label: 'OpenRouter',
    compat: 'openai',
    baseUrl: 'https://openrouter.ai/api/v1',
    model: 'anthropic/claude-sonnet-5-5',
  },
  {
    id: 'openai',
    label: 'OpenAI',
    compat: 'openai',
    baseUrl: 'https://api.openai.com/v1',
    model: 'gpt-4.1-mini',
  },
  {
    id: 'anthropic',
    label: 'Anthropic',
    compat: 'claude',
    baseUrl: 'https://api.anthropic.com',
    model: 'claude-sonnet-5-5',
  },
];

export const EndpointPanel = memo(function EndpointPanel({
  data,
}: {
  data: VoiceModeSettingsUiView;
}) {
  const t = useT();
  const [compat, setCompat] = useState<VoiceEndpointCompat>(data.endpoint_compat);
  const [baseUrl, setBaseUrl] = useState(data.endpoint_base_url);
  const [model, setModel] = useState(data.endpoint_model);
  const [apiKey, setApiKey] = useState('');
  const [models, setModels] = useState<string[]>([]);
  const [loadingModels, setLoadingModels] = useState(false);
  const [modelsErr, setModelsErr] = useState<string | null>(null);
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<VoiceEndpointTestResult | null>(null);
  const [savedNotice, setSavedNotice] = useState(false);
  const [saveErr, setSaveErr] = useState<string | null>(null);
  const mountedRef = useRef(true);
  const savedTimerRef = useRef<number | null>(null);
  const fetchSeqRef = useRef(0);
  const testSeqRef = useRef(0);

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      if (savedTimerRef.current !== null) {
        window.clearTimeout(savedTimerRef.current);
        savedTimerRef.current = null;
      }
    };
  }, []);

  useEffect(() => {
    setCompat(data.endpoint_compat);
    setBaseUrl(data.endpoint_base_url);
    setModel(data.endpoint_model);
  }, [data.endpoint_compat, data.endpoint_base_url, data.endpoint_model]);

  const applyPreset = (preset: Preset) => {
    setCompat(preset.compat);
    setBaseUrl(preset.baseUrl);
    setModel(preset.model);
    setModels([]);
    setTestResult(null);
    setModelsErr(null);
    setSaveErr(null);
  };

  const save = async () => {
    const trimmedKey = apiKey.trim();
    setSaveErr(null);
    try {
      await rpc('ui.voice_save_endpoint', {
        compat,
        base_url: baseUrl.trim(),
        model: model.trim(),
        api_key: trimmedKey ? trimmedKey : null,
      });
      if (!mountedRef.current) return;
      if (trimmedKey) setApiKey('');
      setSavedNotice(true);
      if (savedTimerRef.current !== null) {
        window.clearTimeout(savedTimerRef.current);
      }
      savedTimerRef.current = window.setTimeout(() => {
        savedTimerRef.current = null;
        if (mountedRef.current) setSavedNotice(false);
      }, 1800);
    } catch (err) {
      if (!mountedRef.current) return;
      setSaveErr(err instanceof Error ? err.message : String(err));
    }
  };

  const fetchModels = async () => {
    const seq = ++fetchSeqRef.current;
    setLoadingModels(true);
    setModelsErr(null);
    try {
      const res = await rpc('ui.voice_list_models', {
        compat,
        base_url: baseUrl.trim(),
        api_key: apiKey.trim() || null,
      });
      if (!mountedRef.current || fetchSeqRef.current !== seq) return;
      setModels(res.models.slice(0, 24));
      if (!model.trim() && res.models[0]) {
        setModel(res.models[0]);
      }
    } catch (err) {
      if (!mountedRef.current || fetchSeqRef.current !== seq) return;
      setModelsErr(err instanceof Error ? err.message : String(err));
    } finally {
      if (mountedRef.current && fetchSeqRef.current === seq) {
        setLoadingModels(false);
      }
    }
  };

  const test = async () => {
    const seq = ++testSeqRef.current;
    setTesting(true);
    setTestResult(null);
    try {
      const res = await rpc('ui.voice_test_endpoint', {
        compat,
        base_url: baseUrl.trim(),
        model: model.trim(),
        api_key: apiKey.trim() || null,
      });
      if (!mountedRef.current || testSeqRef.current !== seq) return;
      setTestResult(res);
    } catch (err) {
      if (!mountedRef.current || testSeqRef.current !== seq) return;
      setTestResult({
        ok: false,
        latency_ms: 0,
        tools_supported: false,
        error: err instanceof Error ? err.message : String(err),
      });
    } finally {
      if (mountedRef.current && testSeqRef.current === seq) {
        setTesting(false);
      }
    }
  };

  const dirty =
    compat !== data.endpoint_compat ||
    baseUrl.trim() !== data.endpoint_base_url ||
    model.trim() !== data.endpoint_model ||
    apiKey.trim().length > 0;

  return (
    <div data-ui="settings-row" className="vs-ep-form">
      <span className="vs-sr">{t('vsModeCustomEndpoint')}</span>
      <div style={{ maxWidth: 360 }}>
        <SettingsSegmented<VoiceEndpointCompat>
          value={compat}
          options={[
            { id: 'openai', label: t('vsModeEpOpenai') },
            { id: 'claude', label: t('vsModeEpClaude') },
          ]}
          onChange={(next) => {
            setCompat(next);
            setTestResult(null);
          }}
        />
      </div>

      <div className="vs-ep-presets">
        <span className="vs-ep-presets__label">{t('vsModeEpPresets')}</span>
        {PRESETS.map((preset) => (
          <button
            key={preset.id}
            type="button"
            data-look={baseUrl.trim() === preset.baseUrl ? 'on' : 'off'}
            className="vs-choice-chip"
            onClick={() => applyPreset(preset)}
          >
            {preset.label}
          </button>
        ))}
      </div>

      <div className="vs-ep-grid">
        <label className="vs-ep-field is-wide">
          <span className="vs-ep-label">{t('vsModeEpUrl')}</span>
          <div className="vs-line">
            <input
              type="url"
              value={baseUrl}
              spellCheck={false}
              onChange={(e) => setBaseUrl(e.target.value)}
              placeholder={
                compat === 'claude' ? 'https://api.anthropic.com' : 'http://127.0.0.1:11434/v1'
              }
              className="vs-line__input"
            />
          </div>
        </label>

        <div className="vs-ep-field is-wide">
          <span className="vs-ep-label">{t('vsModeEpModel')}</span>
          <div className="vs-ep-row">
            <div className="vs-line">
              <input
                value={model}
                spellCheck={false}
                onChange={(e) => setModel(e.target.value)}
                placeholder={t('vsModeEpModelPlaceholder')}
                className="vs-line__input"
              />
            </div>
            <SettingsButton
              disabled={loadingModels || !baseUrl.trim()}
              icon={loadingModels ? <LoaderIcon size={12} /> : <SyncIcon size={12} />}
              label={t('vsModeEpFetchModels')}
              onClick={() => void fetchModels()}
            />
          </div>
          {modelsErr && <span className="vs-ep-status is-bad">{modelsErr}</span>}
          {models.length > 0 && (
            <div className="vs-ep-models">
              {models.map((id) => (
                <button
                  key={id}
                  type="button"
                  data-look={model.trim() === id ? 'on' : 'off'}
                  className="vs-choice-chip"
                  onClick={() => setModel(id)}
                >
                  {id}
                </button>
              ))}
            </div>
          )}
        </div>

        <div className="vs-ep-field is-wide">
          <span className="vs-ep-label">{t('vsModeEpKey')}</span>
          <div className="vs-ep-row">
            <div className="vs-line">
              <input
                type="password"
                value={apiKey}
                autoComplete="off"
                spellCheck={false}
                onChange={(e) => setApiKey(e.target.value)}
                placeholder={data.has_api_key ? t('vsModeEpKeySaved') : t('vsModeEpKeyPlaceholder')}
                className="vs-line__input"
              />
            </div>
            {data.has_api_key && (
              <SettingsButton
                label={t('vsModeEpKeyClear')}
                onClick={() => void rpc('ui.voice_clear_api_key').catch(() => {})}
              />
            )}
          </div>
        </div>
      </div>

      <div className="vs-ep-foot">
        <SettingsButton
          tone={dirty ? 'accent' : 'default'}
          icon={savedNotice ? <CheckIcon size={12} /> : undefined}
          label={savedNotice ? t('vsModeEpSaved') : t('vsModeEpSave')}
          onClick={() => void save()}
        />
        <SettingsButton
          disabled={testing || !baseUrl.trim() || !model.trim()}
          icon={testing ? <LoaderIcon size={12} /> : undefined}
          label={testing ? t('vsModeEpTesting') : t('vsModeEpTest')}
          onClick={() => void test()}
        />
        {saveErr && <span className="vs-ep-status is-bad">{saveErr}</span>}
        {testResult && (
          <span
            className={
              testResult.ok
                ? testResult.tools_supported
                  ? 'vs-ep-status is-ok'
                  : 'vs-ep-status is-warn'
                : 'vs-ep-status is-bad'
            }
          >
            {testResult.ok
              ? t(testResult.tools_supported ? 'vsModeEpOkTools' : 'vsModeEpOkNoTools', {
                  ms: testResult.latency_ms,
                })
              : testResult.error}
          </span>
        )}
      </div>

      <div className="vs-mode-note">
        <span className="vs-mode-note__icon">
          <ShieldCheckIcon size={15} />
        </span>
        <span>{t('vsModeEpDirectNote')}</span>
      </div>
    </div>
  );
});
