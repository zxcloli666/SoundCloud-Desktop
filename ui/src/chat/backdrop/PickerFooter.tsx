import { memo } from 'react';
import { useCapabilities } from '../../core';
import type { BackdropLock, BackdropProblemView, BackdropScene } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { navigate } from '../../router';
import {
  Button,
  CloseIcon,
  HourglassIcon,
  ImageIcon,
  LoaderIcon,
  LockIcon,
  SparklesIcon,
  TriangleAlertIcon,
} from '../../ui';
import { backdropErrorKey, formatClockSeconds, lockedSceneKey, starCopyKeys } from './format';

function DropButton({ label, onDrop }: { label: string; onDrop: () => void }) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onClick={onDrop}
      className="ch-bg-foot__drop"
    >
      <CloseIcon size={13} />
    </button>
  );
}

function ProblemBar({
  problem,
  onRetry,
  onPhoto,
  onStored,
  onStorage,
  onDrop,
  onStar,
}: {
  problem: BackdropProblemView;
  onRetry: () => void;
  onPhoto: () => void;
  onStored: () => void;
  onStorage: () => void;
  onDrop: (() => void) | null;
  onStar: () => void;
}) {
  const t = useT();
  const caps = useCapabilities();
  const timeText = formatClockSeconds(problem.left_s);
  const action =
    problem.fix === 'retry' || (problem.fix === 'wait' && problem.left_s === 0)
      ? { label: t('chBgRetry'), run: onRetry }
      : problem.fix === 'photo'
        ? { label: t('chBgPickAgain'), run: onPhoto }
        : problem.fix === 'stored'
          ? { label: t('chBgPickStored'), run: onStored }
          : problem.fix === 'storage'
            ? { label: t('chBgStorage'), run: onStorage }
            : null;

  return (
    <div role="alert" className="ch-bg-bar is-bad">
      <span className="ch-bg-bad">
        <TriangleAlertIcon size={15} />
      </span>
      <span className="ch-bg-bar__text">
        {t(backdropErrorKey(problem.code), { time: timeText })}
      </span>
      {problem.fix === 'wait' && problem.left_s > 0 && !problem.time_in_text && (
        <span className="ch-bg-bar__time">{timeText}</span>
      )}
      {problem.fix === 'star' && caps.payments && (
        <Button
          variant="primary"
          size="sm"
          onClick={() => {
            onStar();
            navigate('/star');
          }}
        >
          STAR
        </Button>
      )}
      {action && (
        <button type="button" onClick={action.run} className="ch-bg-bar__act">
          {action.label}
        </button>
      )}
      {onDrop && <DropButton label={t('chBgDismiss')} onDrop={onDrop} />}
    </div>
  );
}

export const PickerFooter = memo(function PickerFooter({
  lock,
  scene,
  waiting,
  problem,
  uploadingPercent,
  onRetry,
  onPhoto,
  onStored,
  onStorage,
  onDrop,
  onStar,
}: {
  lock: BackdropLock | null;
  scene: BackdropScene;
  waiting: boolean;
  problem: BackdropProblemView | null;
  uploadingPercent: number | null;
  onRetry: () => void;
  onPhoto: () => void;
  onStored: () => void;
  onStorage: () => void;
  onDrop: (() => void) | null;
  onStar: () => void;
}) {
  const t = useT();
  const caps = useCapabilities();

  if (lock === 'role' || lock === 'pending') {
    return (
      <div role="status" data-ui="chat-backdrop-locked" className="ch-bg-lock">
        <span className="ch-bg-lock__ico">
          {lock === 'pending' ? <HourglassIcon size={16} /> : <LockIcon size={16} />}
        </span>
        <p className="ch-bg-lock__title">
          {t(lock === 'pending' ? 'chBgLockedPending' : lockedSceneKey(scene))}
        </p>
      </div>
    );
  }

  if (problem?.fix === 'wait') {
    return (
      <ProblemBar
        problem={problem}
        onRetry={onRetry}
        onPhoto={onPhoto}
        onStored={onStored}
        onStorage={onStorage}
        onDrop={onDrop}
        onStar={onStar}
      />
    );
  }

  if (lock === 'star') {
    const copy = starCopyKeys(scene);
    return (
      <div data-ui="chat-backdrop-locked" className="ch-bg-lock is-star">
        <span className="ch-bg-lock__ico is-star">
          <SparklesIcon size={16} />
        </span>
        <div className="ch-bg-lock__meta">
          <p className="ch-bg-lock__title">{t(copy.title)}</p>
          <p className="ch-bg-lock__body">{t(copy.body)}</p>
        </div>
        {caps.payments && (
          <Button
            variant="primary"
            size="sm"
            onClick={() => {
              onStar();
              navigate('/star');
            }}
          >
            STAR
          </Button>
        )}
      </div>
    );
  }

  if (problem) {
    return (
      <ProblemBar
        problem={problem}
        onRetry={onRetry}
        onPhoto={onPhoto}
        onStored={onStored}
        onStorage={onStorage}
        onDrop={onDrop}
        onStar={onStar}
      />
    );
  }

  if (uploadingPercent !== null) {
    return (
      <div role="status" className="ch-bg-bar is-calm">
        <ImageIcon size={15} className="ch-bg-accent" />
        <span className="ch-bg-bar__text is-num">
          {t('chBgChip', { percent: uploadingPercent })}
        </span>
        {onDrop && <DropButton label={t('chBgCancelUpload')} onDrop={onDrop} />}
      </div>
    );
  }

  if (waiting) {
    return (
      <div role="status" className="ch-bg-linking">
        <LoaderIcon size={13} className="ch-bg-spin" />
        <span>{t('chBgLinking')}</span>
      </div>
    );
  }

  return null;
});
