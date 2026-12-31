import { memo, useCallback, useEffect, useMemo, useState } from 'react';
import { useCapabilities, useMobileUi } from '../core';
import { useT } from '../i18n';
import { Button, Modal, Segmented, UploadIcon } from '../ui';
import { clearRecognizeResult, pickRecognizeFile, startRecognize, stopRecognize } from './actions';
import { RecognizeHistoryList } from './RecognizeHistoryList';
import { RecognizeMatchCard } from './RecognizeMatchCard';
import { RecognizeStatus } from './RecognizeStatus';
import { RecognizeGlyph, RecognizeVisualizer } from './RecognizeVisualizer';
import {
  closeRecognizeModal,
  useRecognizeHistory,
  useRecognizeOpen,
  useRecognizeState,
} from './store';
import type { CaptureSource } from './types';
import './RecognizeModal.css';

type Tab = 'identify' | 'history';

export const RecognizeModal = memo(function RecognizeModal() {
  const t = useT();
  const mobile = useMobileUi();
  const caps = useCapabilities();
  const open = useRecognizeOpen();
  const state = useRecognizeState((s) => s);
  const history = useRecognizeHistory((h) => h.items);
  const [tab, setTab] = useState<Tab>('identify');
  const [chosenSource, setChosenSource] = useState<CaptureSource>(() =>
    state.caps.system_audio ? state.source : 'mic',
  );
  const [localError, setLocalError] = useState<string | null>(null);

  const active = state.phase === 'listening' || state.phase === 'matching';
  const effectiveSource: CaptureSource =
    chosenSource === 'system' && !state.caps.system_audio
      ? 'mic'
      : chosenSource === 'file'
        ? state.caps.system_audio
          ? 'system'
          : 'mic'
        : chosenSource;

  useEffect(() => {
    if (!open) return;
    setTab('identify');
    setLocalError(null);
  }, [open]);

  const handleStart = useCallback((source: CaptureSource) => {
    setLocalError(null);
    void startRecognize(source).catch(() => {
      setLocalError('failed');
    });
  }, []);

  const handleToggle = useCallback(() => {
    if (active) {
      void stopRecognize().catch(() => {});
    } else {
      handleStart(effectiveSource);
    }
  }, [active, effectiveSource, handleStart]);

  const handleSourceChange = useCallback(
    (next: CaptureSource) => {
      setChosenSource(next);
      setLocalError(null);
      if (active) {
        void stopRecognize()
          .catch(() => {})
          .finally(() => handleStart(next));
      }
    },
    [active, handleStart],
  );

  const handleListenAgain = useCallback(() => {
    setLocalError(null);
    void clearRecognizeResult()
      .catch(() => {})
      .finally(() => handleStart(effectiveSource));
  }, [effectiveSource, handleStart]);

  const handleRetry = useCallback(() => {
    handleStart(effectiveSource);
  }, [effectiveSource, handleStart]);

  const handlePickFile = useCallback(() => {
    setLocalError(null);
    void pickRecognizeFile(t('recUploadFile')).catch(() => {
      setLocalError('failed');
    });
  }, [t]);

  const tabOptions = useMemo(
    () => [
      { value: 'identify' as const, label: t('recTabIdentify') },
      {
        value: 'history' as const,
        label:
          history.length > 0 ? `${t('recTabHistory')} (${history.length})` : t('recTabHistory'),
      },
    ],
    [t, history.length],
  );

  const sourceOptions = useMemo(
    () => [
      {
        value: 'system' as const,
        label: t('recSourceSystem'),
        disabled: !state.caps.system_audio,
      },
      {
        value: 'mic' as const,
        label: t('recSourceMic'),
        disabled: !state.caps.mic,
      },
    ],
    [t, state.caps.system_audio, state.caps.mic],
  );

  const errorCode = state.phase === 'error' ? (state.error_code ?? 'failed') : localError;

  if (mobile || !caps.recognize) return null;

  return (
    <Modal
      open={open}
      icon={<RecognizeGlyph size={18} />}
      title={t('recTitle')}
      closeLabel={t('close')}
      onClose={closeRecognizeModal}
      width={440}
    >
      <div className="rec-modal" data-ui="recognize-modal" data-phase={state.phase}>
        <div className="rec-modal__top">
          <Segmented
            options={tabOptions}
            value={tab}
            onChange={setTab}
            ariaLabel={t('recTitle')}
            className="rec-modal__tabs"
          />
        </div>

        {tab === 'history' ? (
          <RecognizeHistoryList items={history} onClose={closeRecognizeModal} />
        ) : (
          <div className="rec-identify">
            <div
              className="rec-source"
              data-ui="recognize-source"
              title={!state.caps.system_audio ? t('recSystemUnsupported') : undefined}
            >
              <Segmented
                options={sourceOptions}
                value={effectiveSource}
                onChange={handleSourceChange}
                ariaLabel={t('recSourceLabel')}
              />
              {!state.caps.system_audio && (
                <p className="rec-source__hint">{t('recSystemUnsupported')}</p>
              )}
            </div>

            {state.phase === 'matched' && state.result ? (
              <RecognizeMatchCard
                match={state.result}
                onListenAgain={handleListenAgain}
                onClose={closeRecognizeModal}
              />
            ) : (
              <div className="rec-stage">
                <RecognizeVisualizer
                  phase={state.phase}
                  actionLabel={active ? t('recStop') : t('recStart')}
                  onToggle={handleToggle}
                />
                <RecognizeStatus
                  phase={state.phase}
                  source={effectiveSource}
                  errorCode={errorCode}
                  active={active}
                  onRetry={handleRetry}
                  onToggle={handleToggle}
                />
                {!active && (
                  <Button
                    variant="ghost"
                    size="sm"
                    pill
                    data-ui="recognize-pick-file"
                    icon={<UploadIcon size={13} />}
                    onClick={handlePickFile}
                  >
                    {t('recUploadFile')}
                  </Button>
                )}
              </div>
            )}
          </div>
        )}
      </div>
    </Modal>
  );
});
