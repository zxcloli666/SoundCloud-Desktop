import { memo } from 'react';
import { type MessageKey, useT } from '../i18n';
import { AlertCircleIcon, Button, SettingsIcon } from '../ui';
import { openRecognizeSettings } from './actions';
import type { CaptureSource, RecognizePhase } from './types';

function errorMessageKey(code: string, source: CaptureSource): MessageKey {
  switch (code) {
    case 'permission_denied':
      return source === 'mic' ? 'recErrPermissionMic' : 'recErrPermissionSystem';
    case 'unsupported':
    case 'unavailable':
      return 'recErrUnsupported';
    case 'no_device':
      return 'recErrNoDevice';
    case 'network':
      return 'recErrNetwork';
    case 'timeout':
      return 'recErrTimeout';
    case 'busy':
      return 'recErrBusy';
    default:
      return 'recErrFailed';
  }
}

export function phaseMessageKey(phase: RecognizePhase): MessageKey {
  switch (phase) {
    case 'listening':
      return 'recPhaseListening';
    case 'matching':
      return 'recPhaseMatching';
    case 'matched':
      return 'recPhaseMatched';
    case 'no_match':
      return 'recPhaseNoMatch';
    default:
      return 'recPhaseIdle';
  }
}

type Props = {
  phase: RecognizePhase;
  source: CaptureSource;
  errorCode: string | null;
  active: boolean;
  onRetry: () => void;
  onToggle: () => void;
};

export const RecognizeStatus = memo(function RecognizeStatus({
  phase,
  source,
  errorCode,
  active,
  onRetry,
  onToggle,
}: Props) {
  const t = useT();

  return (
    <>
      <p className="rec-stage__status">{t(phaseMessageKey(phase))}</p>

      {phase === 'no_match' && (
        <div className="rec-notice">
          <p className="rec-notice__text">{t('recNoMatchHint')}</p>
          <Button variant="primary" size="sm" pill onClick={onRetry}>
            {t('recRetry')}
          </Button>
        </div>
      )}

      {errorCode && (
        <div className="rec-error" role="alert">
          <div className="rec-error__row">
            <AlertCircleIcon size={16} />
            <span>{t(errorMessageKey(errorCode, source))}</span>
          </div>
          <div className="rec-error__actions">
            {errorCode === 'permission_denied' && (
              <Button
                variant="default"
                size="sm"
                pill
                icon={<SettingsIcon size={13} />}
                onClick={() => {
                  void openRecognizeSettings(source);
                }}
              >
                {t('recOpenSettings')}
              </Button>
            )}
            <Button variant="primary" size="sm" pill onClick={onRetry}>
              {t('recRetry')}
            </Button>
          </div>
        </div>
      )}

      {!errorCode && phase !== 'no_match' && (
        <div className="rec-stage__cta">
          <Button variant={active ? 'default' : 'primary'} size="md" pill onClick={onToggle}>
            {active ? t('recStop') : t('recStart')}
          </Button>
        </div>
      )}
    </>
  );
});
