import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { VoiceHistoryRow, VoiceModelInfo } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { MicIcon } from '../../ui';
import { SettingsButton, SettingsCard, SettingsRow } from '../primitives';

const EMPTY_MODELS: VoiceModelInfo[] = [];
const EMPTY_HISTORY: VoiceHistoryRow[] = [];

export const VoiceExtraCards = memo(function VoiceExtraCards() {
  const t = useT();
  const models = useSlice('voice.models', (m) => m?.models ?? EMPTY_MODELS);
  const history = useSlice('voice.history', (h) => h ?? EMPTY_HISTORY);

  return (
    <>
      <SettingsCard title={t('stVoiceModels')} icon={<MicIcon size={17} />}>
        {models.map((m) => (
          <div key={m.id} data-ui="voice-model" data-state={m.state}>
            <SettingsRow title={m.id} desc={`${Math.round(m.size / 1024 / 1024)} MB`}>
              {m.state === 'ready' ? (
                <SettingsButton
                  tone="quiet"
                  label={t('stThemesRemove')}
                  onClick={() => void rpc('voice.model_delete', { id: m.id }).catch(() => {})}
                />
              ) : (
                <SettingsButton
                  tone="accent"
                  label={t('stUpdatesDownload')}
                  onClick={() => void rpc('voice.model_download', { id: m.id }).catch(() => {})}
                />
              )}
            </SettingsRow>
          </div>
        ))}
      </SettingsCard>

      {history.length > 0 && (
        <SettingsCard
          title={t('stVoiceHistory')}
          action={
            <SettingsButton
              tone="quiet"
              label={t('stVoiceHistoryClear')}
              onClick={() => void rpc('voice.history_clear').catch(() => {})}
            />
          }
        >
          {history.slice(0, 10).map((row) => (
            <div key={row.id} data-ui="voice-history-row" className="set-row">
              <div style={{ fontSize: 12.5 }}>{row.heard}</div>
              {row.reply && <div className="set-muted">{row.reply.text}</div>}
            </div>
          ))}
        </SettingsCard>
      )}
    </>
  );
});
