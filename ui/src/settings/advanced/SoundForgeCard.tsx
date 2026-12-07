import { memo } from 'react';
import { useSlice } from '../../core';
import { useLang, useT } from '../../i18n';
import { CpuIcon, formatBytes } from '../../ui';
import { SettingsBlock, SettingsCard, SettingsChip } from '../primitives';

export const SoundForgeCard = memo(function SoundForgeCard() {
  const t = useT();
  const lang = useLang();
  const tr = useSlice('ui.settings_storage', (s) => s?.transcode);

  const ffmpeg = tr?.ffmpeg ?? 'preparing';
  const transcoding = tr?.transcoding ?? 0;
  const working = ffmpeg === 'ready' && transcoding > 0;

  const pillTone: 'ok' | 'accent' | 'warn' | 'bad' = working
    ? 'accent'
    : ffmpeg === 'ready'
      ? 'ok'
      : ffmpeg === 'unavailable'
        ? 'bad'
        : 'warn';

  const pillLabel = working
    ? t('stForgeStatusWorking')
    : ffmpeg === 'ready'
      ? t('stForgeStatusReady')
      : ffmpeg === 'unavailable'
        ? t('stForgeStatusUnavailable')
        : t('stForgeStatusPreparing');

  const statusMsg = working
    ? t('stForgeMsgWorking')
    : ffmpeg === 'ready'
      ? t('stForgeMsgReady')
      : ffmpeg === 'unavailable'
        ? t('stForgeMsgUnavailable')
        : t('stForgeMsgPreparing');

  return (
    <SettingsCard
      title={t('stForgeTitle')}
      desc={t('stForgeDesc')}
      icon={<CpuIcon size={17} />}
      action={<SettingsChip tone={pillTone}>{pillLabel}</SettingsChip>}
    >
      <SettingsBlock>
        <div className="set-grid-3">
          <div className="sound-manual-cell">
            <span className="set-muted">{t('stForgeIncoming')}</span>
            <strong>{tr?.incoming ?? 0}</strong>
            <span className="set-muted">{formatBytes(tr?.incomingBytes ?? 0, lang)}</span>
          </div>
          <div className="sound-manual-cell">
            <span className="set-muted">{t('stForgeWorking')}</span>
            <strong>{transcoding}</strong>
            <span className="set-muted">{pillLabel}</span>
          </div>
          <div className="sound-manual-cell">
            <span className="set-muted">{t('stForgeClean')}</span>
            <strong>{tr?.clean ?? 0}</strong>
            <span className="set-muted">{formatBytes(tr?.cleanBytes ?? 0, lang)}</span>
          </div>
        </div>
        <div className="set-preview-box" style={{ marginTop: 10 }}>
          <span className="set-dot" data-tone={pillTone === 'accent' ? 'ok' : pillTone} />
          <span>{statusMsg}</span>
        </div>
      </SettingsBlock>
    </SettingsCard>
  );
});
