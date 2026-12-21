import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite } from './harness.mjs';

let vite;
let store;
let version = 1;

function setSlice(key, value) {
  version += 1;
  store.apply({ key, version, value });
}

function baseHero(overrides = {}) {
  return {
    star: true,
    enabled: true,
    mode: 'server',
    custom_source: 'local_qwen',
    endpoint_configured: true,
    wake_supported: false,
    chat_enabled: true,
    language: 'ru',
    engine_missing: false,
    models_ready: true,
    orb_mode: 'idle',
    hero_state: 'ready',
    can_talk: true,
    listening: false,
    live_speech: false,
    thinking: false,
    voice_gender: 'female',
    hotkey: 'Alt+Space',
    hold: false,
    input: null,
    ...overrides,
  };
}

function baseMode(overrides = {}) {
  const mode = overrides.mode ?? 'server';
  const custom_source = overrides.custom_source ?? 'local_qwen';
  return {
    mode,
    options: [
      {
        mode: 'server',
        selected: mode === 'server',
        disk_bytes: 0,
        stt_local: false,
        llm_source: 'server',
        tts_local: false,
      },
      {
        mode: 'hybrid',
        selected: mode === 'hybrid',
        disk_bytes: 258_820_008,
        stt_local: true,
        llm_source: 'server',
        tts_local: false,
      },
      {
        mode: 'pc',
        selected: mode === 'pc',
        disk_bytes: 1_740_105_504,
        stt_local: true,
        llm_source: overrides.pc_llm_enabled === false ? 'offline' : 'server',
        tts_local: true,
      },
      {
        mode: 'custom',
        selected: mode === 'custom',
        disk_bytes: custom_source === 'local_qwen' ? 4_481_043_392 : 1_740_105_504,
        stt_local: true,
        llm_source: custom_source,
        tts_local: true,
      },
    ],
    pc_llm_enabled: true,
    custom_source,
    selected_qwen: 'qwen-llm-4b',
    qwen_models: [
      {
        id: 'qwen-llm-2b',
        tier: '2b',
        params: '2B',
        size_bytes: 1_280_835_840,
        done_bytes: 0,
        min_vram_bytes: 2_147_483_648,
        quality: 2,
        fit: 'ideal',
        recommended: false,
        selected: false,
        state: 'missing',
      },
      {
        id: 'qwen-llm-4b',
        tier: '4b',
        params: '4B',
        size_bytes: 2_740_937_888,
        done_bytes: 2_740_937_888,
        min_vram_bytes: 4_294_967_296,
        quality: 3,
        fit: 'ideal',
        recommended: true,
        selected: true,
        state: 'ready',
      },
      {
        id: 'qwen-llm-9b',
        tier: '9b',
        params: '9B',
        size_bytes: 5_680_522_464,
        done_bytes: 0,
        min_vram_bytes: 8_589_934_592,
        quality: 4,
        fit: 'fits',
        recommended: false,
        selected: false,
        state: 'missing',
      },
      {
        id: 'qwen-llm-27b',
        tier: '27b',
        params: '27B',
        size_bytes: 16_740_812_704,
        done_bytes: 0,
        min_vram_bytes: 21_474_836_480,
        quality: 5,
        fit: 'cpu_only',
        recommended: false,
        selected: false,
        state: 'missing',
      },
    ],
    hardware: {
      gpu_name: 'Apple M3 Pro',
      vram_bytes: 19_327_352_832,
      ram_bytes: 19_327_352_832,
      unified_memory: true,
      backend: 'metal',
      recommended_qwen: 'qwen-llm-4b',
    },
    llama_running: false,
    llama_model: null,
    llama_engine_available: false,
    endpoint_compat: 'openai',
    endpoint_base_url: 'http://127.0.0.1:11434/v1',
    endpoint_model: 'qwen3.5:4b',
    has_api_key: true,
    endpoint_configured: true,
    language: 'ru',
    ...overrides,
  };
}

function baseActivation(overrides = {}) {
  return {
    hotkey: 'Alt+Space',
    hold: false,
    hotkey_status: null,
    hotkey_problem: null,
    headset: 'none',
    headset_on: false,
    headset_phase: 'idle',
    headset_learn_ms: 0,
    headset_dots: 0,
    wake_supported: false,
    wake_on: true,
    wake_sensitivity: 0.5,
    echo_off: false,
    wake_names: ['Лоля'],
    wake_false_today: 0,
    wake_false_warn: false,
    wake_hours: [],
    follow_after: 5,
    follow_after_options: [
      { seconds: 0, selected: false },
      { seconds: 5, selected: true },
      { seconds: 10, selected: false },
    ],
    follow_talk: 20,
    follow_talk_options: [
      { seconds: 10, selected: false },
      { seconds: 20, selected: true },
      { seconds: 40, selected: false },
    ],
    ...overrides,
  };
}

function baseVoices(overrides = {}) {
  return {
    mode: 'server',
    server_locked: true,
    selected: 'loli',
    has_server: true,
    server: true,
    speed: 1,
    pitch: 0,
    duck: 0.3,
    replies: true,
    speak_mode: 'with_music',
    speak_device: null,
    outputs: [],
    voices: [
      {
        id: 'loli',
        model: 'qwen-loli',
        langs: ['RU', 'EN'],
        tags: ['cute', 'bright'],
        has_server: true,
        served: true,
      },
      {
        id: 'af_heart',
        model: 'kokoro',
        langs: ['EN'],
        tags: ['clear'],
        has_server: false,
        served: false,
      },
    ],
    ...overrides,
  };
}

before(async () => {
  vite = await createUiVite();
  store = await vite.ssrLoadModule('/src/core/store.ts');
  setSlice('settings', { language: 'ru' });
});

after(async () => {
  await vite.close();
});

test('VoiceSection gates all of Loli behind STAR even in custom mode', async () => {
  const { VoiceSection } = await vite.ssrLoadModule('/src/settings/voice/VoiceSection.tsx');
  setSlice('ui.voice_hero', baseHero({ star: false, mode: 'custom' }));
  setSlice('ui.voice_mode', baseMode({ mode: 'custom' }));

  const html = renderToStaticMarkup(createElement(VoiceSection));
  assert.match(html, /vs-locked/);
  assert.doesNotMatch(html, /voice-mode-custom/);
});

test('ModeCard renders 4 modes and ActivationCard shows wake switch notice in server mode', async () => {
  const { ModeCard } = await vite.ssrLoadModule('/src/settings/voice/ModeCard.tsx');
  const { ActivationCard } = await vite.ssrLoadModule('/src/settings/voice/ActivationCard.tsx');

  setSlice('ui.voice_mode', baseMode({ mode: 'server' }));
  setSlice('ui.voice_settings_activation', baseActivation({ wake_supported: false }));

  const modeHtml = renderToStaticMarkup(createElement(ModeCard));
  assert.match(modeHtml, /aria-checked="true"[^>]*data-ui="voice-mode-server"/);
  assert.match(modeHtml, /data-ui="voice-mode-hybrid"/);
  assert.match(modeHtml, /data-ui="voice-mode-pc"/);
  assert.match(modeHtml, /data-ui="voice-mode-custom"/);

  const actHtml = renderToStaticMarkup(createElement(ActivationCard));
  assert.match(actHtml, /vs-wake-unavail/);
  assert.match(actHtml, /vsActSwitchHybrid/);
});

test('ModeCard renders Qwen catalog with GPU hardware and recommendation in custom local_qwen mode', async () => {
  const { ModeCard } = await vite.ssrLoadModule('/src/settings/voice/ModeCard.tsx');
  setSlice('ui.voice_mode', baseMode({ mode: 'custom', custom_source: 'local_qwen' }));

  const html = renderToStaticMarkup(createElement(ModeCard));
  assert.match(html, /vs-hw-banner/);
  assert.match(html, /vsModeHwUnified/);
  assert.match(html, /vsModeLlamaMissing/);
  assert.match(html, /vs-qwen-list/);
  assert.match(html, /vs-qual-bars/);
  assert.match(html, /vsModeRecommended/);
});

test('ModeCard renders OpenAI/Claude endpoint form and presets in custom endpoint mode', async () => {
  const { ModeCard } = await vite.ssrLoadModule('/src/settings/voice/ModeCard.tsx');
  setSlice('ui.voice_mode', baseMode({ mode: 'custom', custom_source: 'endpoint' }));

  const html = renderToStaticMarkup(createElement(ModeCard));
  assert.match(html, /vs-ep-form/);
  assert.match(html, /Ollama/);
  assert.match(html, /LM Studio/);
  assert.match(html, /OpenRouter/);
  assert.match(html, /Anthropic/);
  assert.match(html, /127\.0\.0\.1:11434\/v1/);
});

test('VoicePickerCard reflects server_locked state cleanly without obsolete server toggle', async () => {
  const { VoicePickerCard } = await vite.ssrLoadModule('/src/settings/voice/VoicePickerCard.tsx');
  setSlice('ui.voice_settings_voices', baseVoices({ server_locked: true }));

  const html = renderToStaticMarkup(createElement(VoicePickerCard));
  assert.match(html, /vs-voices-grid/);
  assert.match(html, /vsVoiceServerHint/);
  assert.doesNotMatch(html, /vsSpeakServer/);
});
