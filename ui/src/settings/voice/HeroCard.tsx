import { type FormEvent, memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { VoiceGender, VoiceHeroState, VoiceLanguage, VoiceMode } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import {
  ArrowRightIcon,
  CheckIcon,
  DownloadIcon,
  HotkeyCaps,
  KeyboardIcon,
  LoaderIcon,
  Switch,
  SyncIcon,
  useFormatBytes,
} from '../../ui';
import { VxMic, VxStop } from '../../voice/icons';
import { Orb } from '../../voice/Orb';
import { SettingsButton, SettingsSegmented } from '../primitives';
import { VoicePill } from './Block';

const LANG_OPTIONS: ReadonlyArray<{ id: VoiceLanguage; label: string }> = [
  { id: 'ru', label: 'RU' },
  { id: 'en', label: 'EN' },
];

function heroStateKey(state: VoiceHeroState, gender: VoiceGender): MessageKey {
  switch (state) {
    case 'missing':
      return 'vsHeroStateMissing';
    case 'off':
      return gender === 'male' ? 'vsHeroStateOffMale' : 'vsHeroStateOff';
    case 'models':
      return 'vsHeroStateModels';
    case 'downloading':
      return 'vsHeroStateDownloading';
    case 'broken':
      return 'vsHeroStateBroken';
    case 'ready':
      return gender === 'male' ? 'vsHeroStateReadyMale' : 'vsHeroStateReady';
    case 'listening':
      return 'vsHeroStateListening';
    case 'thinking':
      return 'vsHeroStateThinking';
    case 'asking':
      return 'vsHeroStateAsking';
    case 'speaking':
      return 'vsHeroStateSpeaking';
    case 'error':
      return 'vsHeroStateError';
  }
}

const SpeechBar = memo(function SpeechBar({
  live,
  thinking,
}: {
  live: boolean;
  thinking: boolean;
}) {
  const t = useT();
  const partial = useSlice('ui.voice_heard', (h) => h?.partial ?? '');
  const [draft, setDraft] = useState('');

  const submit = (e: FormEvent) => {
    e.preventDefault();
    const value = draft.trim();
    if (!value) return;
    void rpc('voice.text', { text: value }).catch(() => {});
    setDraft('');
  };

  if (live) {
    return (
      <div className="vs-speech vs-speech--live">
        <span className="vs-speech__dot" aria-hidden="true" />
        <span className={partial ? 'vs-speech__live-text' : 'vs-speech__live-text is-empty'}>
          {partial || (thinking ? t('vxHudThinking') : t('vsHeroSayIt'))}
        </span>
      </div>
    );
  }

  return (
    <form onSubmit={submit} className="vs-speech">
      <span className="vs-speech__icon">
        <KeyboardIcon size={15} />
      </span>
      <input
        value={draft}
        onChange={(e) => setDraft(e.target.value)}
        placeholder={t('vxQuote', { text: t('vsHeroExample') })}
        aria-label={t('vsHeroTypeLabel')}
        className="vs-speech__input"
      />
      {draft.trim() && (
        <button type="submit" aria-label={t('vsHeroSend')} className="vs-speech__send">
          <ArrowRightIcon size={14} />
        </button>
      )}
    </form>
  );
});

const MODE_LABEL_KEYS: Record<VoiceMode, MessageKey> = {
  server: 'vsModeServer',
  hybrid: 'vsModeHybrid',
  pc: 'vsModePc',
  custom: 'vsModeCustom',
};

const ModelsLine = memo(function ModelsLine({ quiet, mode }: { quiet: boolean; mode: VoiceMode }) {
  const t = useT();
  const bytes = useFormatBytes();
  const summary = useSlice('ui.voice_models_summary', (s) => s);
  if (mode === 'server') {
    return (
      <VoicePill tone="ok">
        <CheckIcon size={11} />
        {t('vsHeroNoDownloads')}
      </VoicePill>
    );
  }
  if (!summary || summary.required === 0) return null;

  if (summary.downloading) {
    return (
      <div className="vs-prog-row">
        <LoaderIcon size={14} />
        <span className="vs-prog-track">
          <span
            className="vs-prog-fill"
            style={{ transform: `scaleX(${summary.percent / 100})` }}
          />
        </span>
        <span className="vs-prog-num">
          {summary.percent}% · {bytes(summary.done)} / {bytes(summary.total)}
        </span>
      </div>
    );
  }

  if (summary.ready === summary.required) {
    return (
      <VoicePill tone="ok">
        <CheckIcon size={11} />
        {t('vsHeroModelsReady')}
      </VoicePill>
    );
  }

  if (quiet) return null;

  return (
    <SettingsButton
      tone="accent"
      icon={summary.broken ? <SyncIcon size={12} /> : <DownloadIcon size={13} />}
      label={t(summary.broken ? 'vsHeroRepair' : 'vsHeroDownload', {
        size: bytes(summary.missing_bytes),
      })}
      onClick={() => void rpc('ui.voice_download_missing').catch(() => {})}
    />
  );
});

const TurnOnButton = memo(function TurnOnButton({ needsEndpoint }: { needsEndpoint: boolean }) {
  const t = useT();
  const bytes = useFormatBytes();
  const missingBytes = useSlice('ui.voice_models_summary', (s) =>
    s && s.required > 0 && !s.downloading && s.ready < s.required ? s.missing_bytes : null,
  );
  if (needsEndpoint) {
    return (
      <SettingsButton
        tone="accent"
        label={t('vsHeroSetupAi')}
        onClick={() => {
          document.getElementById('voice-mode-card')?.scrollIntoView({ behavior: 'smooth' });
        }}
      />
    );
  }
  return (
    <SettingsButton
      tone="accent"
      icon={missingBytes !== null ? <DownloadIcon size={13} /> : undefined}
      label={
        missingBytes !== null
          ? t('vsHeroTurnOnSize', { size: bytes(missingBytes) })
          : t('vsHeroTurnOn')
      }
      onClick={() => void rpc('ui.voice_turn_on').catch(() => {})}
    />
  );
});

export const HeroCard = memo(function HeroCard() {
  const t = useT();
  const hero = useSlice('ui.voice_hero', (h) => h);
  const perf = useSlice('settings.desktop', (s) => s?.perf_mode ?? 'beauty');
  if (!hero) return null;

  const talk = () => void rpc('ui.voice_toggle_mic', { source: 'hud' }).catch(() => {});

  return (
    <section data-ui="voice-hero" className="vs-hero">
      {perf === 'beauty' && (
        <span
          aria-hidden="true"
          className="vs-hero__bloom"
          style={{ opacity: hero.can_talk ? 1 : 0.45 }}
        />
      )}
      <span aria-hidden="true" className="vs-hero__sheen" />
      <div className="vs-hero__row">
        <Orb
          size={148}
          mode={hero.orb_mode}
          input={hero.input}
          label={hero.listening ? t('vxHudStop') : t('vxMicTalk')}
          onClick={hero.can_talk ? talk : undefined}
        />
        <div className="vs-hero__main">
          <div className="vs-hero__top">
            <div className="vs-hero__titles">
              <p className="vs-hero__state">
                {t(heroStateKey(hero.hero_state, hero.voice_gender))}
              </p>
              <h3 className="vs-hero__name">{t('vxAssistant')}</h3>
              <div className="vs-hero__mode-pill">
                <VoicePill tone={hero.mode === 'server' ? 'ok' : 'accent'}>
                  {t(MODE_LABEL_KEYS[hero.mode])}
                </VoicePill>
              </div>
            </div>
            <div data-ui="settings-row" className="vs-hero__lang">
              <span className="vs-sr">{t('vsHeroLanguage')}</span>
              <SettingsSegmented<VoiceLanguage>
                value={hero.language}
                options={LANG_OPTIONS}
                onChange={(language) => void rpc('voice.patch', { language }).catch(() => {})}
              />
            </div>
            <span data-ui="settings-row">
              <span className="vs-sr">{t('vsHeroToggle')}</span>
              <Switch
                checked={hero.enabled}
                label={t('vsHeroToggle')}
                onChange={(enabled) => void rpc('voice.patch', { enabled }).catch(() => {})}
              />
            </span>
          </div>

          <SpeechBar live={hero.live_speech} thinking={hero.thinking} />

          <div className="vs-hero__foot">
            {hero.engine_missing ? (
              <>
                <VoicePill tone="bad">{t('vsHeroEngineMissing')}</VoicePill>
                <SettingsButton
                  icon={<SyncIcon size={12} />}
                  label={t('vxFixRetry')}
                  onClick={talk}
                />
              </>
            ) : !hero.enabled ? (
              <TurnOnButton
                needsEndpoint={
                  hero.mode === 'custom' &&
                  hero.custom_source === 'endpoint' &&
                  !hero.endpoint_configured
                }
              />
            ) : hero.models_ready ? (
              <>
                <SettingsButton
                  tone="accent"
                  icon={hero.listening ? <VxStop size={11} /> : <VxMic size={13} />}
                  label={hero.listening ? t('vxHudStop') : t('vxMicTalk')}
                  onClick={talk}
                />
                {hero.hotkey && (
                  <span className="vs-hero__hk">
                    <span>{hero.hold ? t('vsHeroOrHold') : t('vsHeroOrPress')}</span>
                    <HotkeyCaps value={hero.hotkey} />
                  </span>
                )}
              </>
            ) : null}
            <span className="vs-hero__right">
              <ModelsLine quiet={!hero.enabled} mode={hero.mode} />
            </span>
          </div>
        </div>
      </div>
    </section>
  );
});
