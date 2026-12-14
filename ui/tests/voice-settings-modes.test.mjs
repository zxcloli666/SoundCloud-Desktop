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
    modeLabel: 'server',
    micGranted: true,
    micStatus: 'granted',
    modelsReady: true,
    ready: true,
    zeroDisk: true,
    cta: 'none',
    error: null,
    phase: 'idle',
    language: 'ru',
    ...overrides,
  };
}

function baseMode(overrides = {}) {
  const mode = overrides.mode ?? 'server';
  const customSource = overrides.customSource ?? 'local_qwen';
  return {
    mode,
    options: [
      {
        mode: 'server',
        selected: mode === 'server',
        diskBytes: 0,
        sttLocal: false,
        llmSource: 'server',
        ttsLocal: false,
      },
      {
        mode: 'hybrid',
        selected: mode === 'hybrid',
        diskBytes: 258_820_008,
        sttLocal: true,
        llmSource: 'server',
        ttsLocal: false,
      },
      {
        mode: 'pc',
        selected: mode === 'pc',
        diskBytes: 1_740_105_504,
        sttLocal: true,
        llmSource: overrides.pcLlmEnabled === false ? 'offline' : 'server',
        ttsLocal: true,
      },
      {
        mode: 'custom',
        selected: mode === 'custom',
        diskBytes: customSource === 'local_qwen' ? 4_481_043_392 : 1_740_105_504,
        sttLocal: true,
        llmSource: customSource,
        ttsLocal: true,
      },
    ],
    pcLlmEnabled: true,
    customSource,
    selectedQwen: 'qwen-llm-4b',
    qwenModels: [
      {
        id: 'qwen-llm-2b',
        tier: '2b',
        params: '2B',
        sizeBytes: 1_280_835_840,
        doneBytes: 0,
        minVramBytes: 2_147_483_648,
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
        sizeBytes: 2_740_937_888,
        doneBytes: 2_740_937_888,
        minVramBytes: 4_294_967_296,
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
        sizeBytes: 5_680_522_464,
        doneBytes: 0,
        minVramBytes: 8_589_934_592,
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
        sizeBytes: 16_740_812_704,
        doneBytes: 0,
        minVramBytes: 21_474_836_480,
        quality: 5,
        fit: 'cpu_only',
        recommended: false,
        selected: false,
        state: 'missing',
      },
    ],
    hardware: {
      gpuName: 'Apple M3 Pro',
      vramBytes: 19_327_352_832,
      ramBytes: 19_327_352_832,
      unifiedMemory: true,
      backend: 'metal',
      recommendedQwen: 'qwen-llm-4b',
    },
    llamaRunning: false,
    llamaModel: null,
    llamaEngineAvailable: false,
    endpointCompat: 'openai',
    endpointBaseUrl: 'http://127.0.0.1:11434/v1',
    endpointModel: 'qwen3.5:4b',
    hasApiKey: true,
    endpointConfigured: true,
    language: 'ru',
    ...overrides,
  };
}

function baseActivation(overrides = {}) {
  return {
    wakeEnabled: true,
    wakeSupported: false,
    wakePhrase: 'Лоля',
    hotkey: 'Alt+Space',
    hotkeyHint: null,
    hotkeyProblem: null,
    headsetPhase: 'idle',
    headsetGesture: null,
    headsetSecondsLeft: 0,
    followAfterOptions: [
      { seconds: 0, selected: false },
      { seconds: 5, selected: true },
      { seconds: 10, selected: false },
    ],
    followTalkOptions: [
      { seconds: 10, selected: false },
      { seconds: 20, selected: true },
      { seconds: 40, selected: false },
    ],
    ...overrides,
  };
}

function baseVoices(overrides = {}) {
  return {
    selected: 'loli',
    serverLocked: true,
    replies: true,
    speed: 1,
    pitch: 0,
    duck: 0.3,
    speakMode: 'with_music',
    speakDevice: null,
    outputs: [],
    previewing: null,
    voices: [
      {
        id: 'loli',
        name: 'Лоля',
        gender: 'female',
        langs: ['RU', 'EN'],
        hasServer: true,
        served: true,
        model: 'qwen-loli',
        tags: ['cute', 'bright'],
        previewing: false,
      },
      {
        id: 'af_heart',
        name: 'Heart',
        gender: 'female',
        langs: ['EN'],
        hasServer: false,
        served: false,
        model: 'kokoro',
        tags: ['clear'],
        previewing: false,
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
  setSlice('ui.voice_settings_activation', baseActivation({ wakeSupported: false }));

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
  setSlice('ui.voice_mode', baseMode({ mode: 'custom', customSource: 'local_qwen' }));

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
  setSlice('ui.voice_mode', baseMode({ mode: 'custom', customSource: 'endpoint' }));

  const html = renderToStaticMarkup(createElement(ModeCard));
  assert.match(html, /vs-ep-form/);
  assert.match(html, /Ollama/);
  assert.match(html, /LM Studio/);
  assert.match(html, /OpenRouter/);
  assert.match(html, /Anthropic/);
  assert.match(html, /127\.0\.0\.1:11434\/v1/);
});

test('VoicePickerCard reflects serverLocked state cleanly without obsolete server toggle', async () => {
  const { VoicePickerCard } = await vite.ssrLoadModule('/src/settings/voice/VoicePickerCard.tsx');
  setSlice('ui.voice_settings_voices', baseVoices({ serverLocked: true }));

  const html = renderToStaticMarkup(createElement(VoicePickerCard));
  assert.match(html, /vs-voices-grid/);
  assert.match(html, /vsVoiceServerHint/);
  assert.doesNotMatch(html, /vsSpeakServer/);
});
