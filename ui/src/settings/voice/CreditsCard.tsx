import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { VoiceCredit, VoiceCreditGroup, VoiceCreditUse } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { OpenExternalIcon } from '../../ui';
import { SettingsCard } from '../primitives';
import { BookOpenIcon } from './voiceIcons';

const GROUP_KEYS: Record<VoiceCreditGroup, MessageKey> = {
  data: 'vsCreditsGroupData',
  models: 'vsCreditsGroupModels',
  code: 'vsCreditsGroupCode',
};

const USE_KEYS: Record<VoiceCreditUse, MessageKey> = {
  stress: 'vsCreditsUseStress',
  lexicon: 'vsCreditsUseLexicon',
  vad: 'vsCreditsUseVad',
  asr_ru: 'vsCreditsUseAsrRu',
  asr_en: 'vsCreditsUseAsrEn',
  voice_en: 'vsCreditsUseVoiceEn',
  voice_data: 'vsCreditsUseVoiceData',
  voice_base: 'vsCreditsUseVoiceBase',
  engine: 'vsCreditsUseEngine',
  tensor: 'vsCreditsUseTensor',
  runtime: 'vsCreditsUseRuntime',
  inference: 'vsCreditsUseInference',
  echo: 'vsCreditsUseEcho',
  resample: 'vsCreditsUseResample',
  stretch: 'vsCreditsUseStretch',
};

const CreditRow = memo(function CreditRow({ credit }: { credit: VoiceCredit }) {
  const t = useT();
  const useText = t(USE_KEYS[credit.use_kind]);
  return (
    <button
      type="button"
      className="vs-credit"
      aria-label={t('vsCreditsOpen', { name: credit.name })}
      onClick={() => void rpc('opener.open_url', { url: credit.url }).catch(() => {})}
    >
      <span style={{ minWidth: 0, flex: 1 }}>
        <span className="vs-credit__name">
          <span className="set-truncate">{credit.name}</span>
          <OpenExternalIcon size={11} />
        </span>
        <span className="vs-credit__desc">{credit.by ? `${useText} · ${credit.by}` : useText}</span>
      </span>
      <span className="vs-credit__lic">{credit.license}</span>
    </button>
  );
});

export const CreditsCard = memo(function CreditsCard() {
  const t = useT();
  const data = useSlice('ui.voice_settings_credits', (c) => c);
  if (!data) return null;

  return (
    <SettingsCard
      title={t('vsCreditsTitle')}
      icon={<BookOpenIcon size={17} />}
      action={<span className="vs-prog-num">{data.total}</span>}
    >
      <div data-ui="voice-credits" className="vs-credits">
        {data.groups.map((section) => (
          <section key={section.group}>
            <h4 className="vs-credits__group-title">{t(GROUP_KEYS[section.group])}</h4>
            <div className="vs-credits__grid">
              {section.items.map((credit) => (
                <CreditRow key={credit.id} credit={credit} />
              ))}
            </div>
          </section>
        ))}
      </div>
    </SettingsCard>
  );
});
