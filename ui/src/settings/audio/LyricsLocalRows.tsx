import { memo, useState } from 'react';
import { rpc, useCapabilities, useMobileUi, useSlice } from '../../core';
import { useT } from '../../i18n';
import { modelErrorKey, sameAlignModel } from '../../lyrics/lyricsSyncError';
import {
  AlertCircleIcon,
  CheckIcon,
  DownloadIcon,
  Meter,
  Switch,
  TrashIcon,
  useFormatBytes,
} from '../../ui';
import { SettingsButton, SettingsChip, SettingsRow } from '../primitives';

const AutoSyncRow = memo(function AutoSyncRow() {
  const t = useT();
  const autoEnabled = useSlice('settings.desktop', (s) => s?.lyrics_local_autosync ?? true);
  const modelState = useSlice('lyrics_align.model', (m) => m?.state ?? 'missing');
  const [confirming, setConfirming] = useState(false);

  const onToggle = (next: boolean) => {
    if (next) {
      setConfirming(true);
      return;
    }
    setConfirming(false);
    void rpc('settings.desktop_patch', { lyrics_local_autosync: false }).catch(() => {});
  };

  const confirmEnable = () => {
    setConfirming(false);
    void rpc('settings.desktop_patch', { lyrics_local_autosync: true }).catch(() => {});
  };

  return (
    <>
      <SettingsRow
        title={t('stLyricsAutoSync')}
        desc={t('stLyricsAutoSyncDesc')}
        value={
          autoEnabled && modelState !== 'ready' && modelState !== 'downloading' ? (
            <SettingsChip>{t('lySyncAutoNeedsModel')}</SettingsChip>
          ) : undefined
        }
      >
        <Switch checked={autoEnabled} label={t('stLyricsAutoSync')} onChange={onToggle} />
      </SettingsRow>
      {confirming && (
        <div className="set-notice" role="alert">
          <span className="set-notice__icon">
            <AlertCircleIcon size={15} />
          </span>
          <div className="set-notice__body">
            <span>{t('stLyricsAutoSyncWarn')}</span>
            <div style={{ display: 'flex', gap: 8 }}>
              <SettingsButton
                tone="accent"
                label={t('stLyricsAutoSyncEnable')}
                onClick={confirmEnable}
              />
              <SettingsButton
                tone="quiet"
                label={t('cancel')}
                onClick={() => setConfirming(false)}
              />
            </div>
          </div>
        </div>
      )}
    </>
  );
});

const LocalModelRow = memo(function LocalModelRow() {
  const t = useT();
  const formatBytes = useFormatBytes();
  const model = useSlice('lyrics_align.model', (m) => m, sameAlignModel);

  const state = model?.state ?? 'missing';
  const sizeBytes = model?.size_bytes ?? 0;
  const doneBytes = model?.done_bytes ?? 0;
  const pct = model?.percent ?? 0;
  const sizeLabel = sizeBytes > 0 ? formatBytes(sizeBytes) : '...';

  const download = () => {
    void rpc('lyrics_align.model_download', {}).catch(() => {});
  };

  const remove = () => {
    void rpc('lyrics_align.model_delete').catch(() => {});
  };

  if (state === 'downloading') {
    return (
      <div data-ui="lyrics-local-model" data-state={state} className="set-rule-top">
        <SettingsRow
          title={t('stLyricsLocalModel')}
          desc={`${pct}% · ${formatBytes(doneBytes)} / ${sizeLabel}`}
          stacked
        >
          <div className="set-inline-row" style={{ gap: 10 }}>
            <div style={{ flex: 1, minWidth: 120 }}>
              <Meter value={pct / 100} tone="accent" label={t('stLyricsLocalModel')} />
            </div>
            <SettingsButton
              tone="quiet"
              label={t('cancel')}
              onClick={() => void rpc('lyrics_align.model_cancel').catch(() => {})}
            />
          </div>
        </SettingsRow>
      </div>
    );
  }

  if (state === 'partial') {
    return (
      <div data-ui="lyrics-local-model" data-state={state} className="set-rule-top">
        <SettingsRow
          title={t('stLyricsLocalModel')}
          desc={t('stLyricsLocalModelPartial', {
            done: formatBytes(doneBytes),
            total: sizeLabel,
          })}
          stacked
        >
          <div className="set-inline-row" style={{ gap: 8 }}>
            <div style={{ flex: 1, minWidth: 120 }}>
              <Meter value={pct / 100} tone="warn" label={t('stLyricsLocalModel')} />
            </div>
            <SettingsButton
              tone="accent"
              icon={<DownloadIcon size={13} />}
              label={t('stLyricsLocalModelResume')}
              onClick={download}
            />
            <button
              type="button"
              className="set-btn"
              data-tone="erase"
              title={t('stLyricsLocalModelDelete')}
              aria-label={t('stLyricsLocalModelDelete')}
              onClick={remove}
            >
              <TrashIcon size={14} />
            </button>
          </div>
        </SettingsRow>
      </div>
    );
  }

  if (state === 'ready') {
    return (
      <div data-ui="lyrics-local-model" data-state={state} className="set-rule-top">
        <SettingsRow
          title={t('stLyricsLocalModel')}
          desc={t('stLyricsLocalModelReady', { size: sizeLabel })}
          value={
            <SettingsChip tone="ok">
              <CheckIcon size={11} />
              <span>{t('lySyncLocalReady')}</span>
            </SettingsChip>
          }
        >
          <button
            type="button"
            className="set-btn"
            data-tone="erase"
            title={t('stLyricsLocalModelDelete')}
            aria-label={t('stLyricsLocalModelDelete')}
            onClick={remove}
          >
            <TrashIcon size={14} />
          </button>
        </SettingsRow>
      </div>
    );
  }

  if (state === 'corrupt') {
    return (
      <div data-ui="lyrics-local-model" data-state={state} className="set-rule-top">
        <SettingsRow
          title={t('stLyricsLocalModel')}
          desc={t('stLyricsLocalModelCorrupt')}
          value={<SettingsChip tone="bad">{t('lySyncModelCorrupt')}</SettingsChip>}
        >
          <SettingsButton
            tone="danger"
            icon={<DownloadIcon size={13} />}
            label={t('stLyricsLocalModelRepair')}
            onClick={download}
          />
        </SettingsRow>
      </div>
    );
  }

  return (
    <div data-ui="lyrics-local-model" data-state={state} className="set-rule-top">
      <SettingsRow
        title={t('stLyricsLocalModel')}
        desc={
          model?.error
            ? t(modelErrorKey(model.error))
            : t('stLyricsLocalModelDesc', { size: sizeLabel })
        }
      >
        <SettingsButton
          tone="accent"
          icon={<DownloadIcon size={13} />}
          label={t('stLyricsLocalModelDownload')}
          onClick={download}
        />
      </SettingsRow>
    </div>
  );
});

export const LyricsLocalRows = memo(function LyricsLocalRows() {
  const caps = useCapabilities();
  const mobile = useMobileUi();
  if (!caps.lyrics_align || mobile) return null;
  return (
    <>
      <AutoSyncRow />
      <LocalModelRow />
    </>
  );
});
