import { memo } from 'react';
import { useSlice } from '../core';
import type { ImportStage } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { CheckIcon, LoaderIcon } from '../ui';
import { ImportBar } from './ImportBar';
import { formatEta, STAGE_KEY } from './importFormat';
import './ImportProgressPanel.css';

const STEPS: ReadonlyArray<Exclude<ImportStage, 'done'>> = [
  'reading',
  'matching',
  'review',
  'saving',
];

type ProgSnap = {
  stage: ImportStage | null;
  current: number;
  total: number;
  found: number;
  missed: number;
  partial: boolean;
  hasProgress: boolean;
  etaMs: number | null;
};

const sameProg = (a: ProgSnap, b: ProgSnap) =>
  a.stage === b.stage &&
  a.current === b.current &&
  a.total === b.total &&
  a.found === b.found &&
  a.missed === b.missed &&
  a.partial === b.partial &&
  a.hasProgress === b.hasProgress &&
  a.etaMs === b.etaMs;

const Steps = memo(function Steps({ active }: { active: number }) {
  const t = useT();
  return (
    <div className="imp-steps">
      {STEPS.map((step, index) => {
        const done = index < active;
        const curr = index === active;
        return (
          <div key={step} className="imp-step">
            <div
              className={
                done ? 'imp-step__dot is-done' : curr ? 'imp-step__dot is-curr' : 'imp-step__dot'
              }
            >
              {done ? (
                <CheckIcon size={12} />
              ) : curr && step !== 'review' ? (
                <LoaderIcon size={12} className="sw-spin" />
              ) : (
                index + 1
              )}
            </div>
            <span className={curr ? 'imp-step__label is-curr' : 'imp-step__label'}>
              {t(STAGE_KEY[step])}
            </span>
            {index < STEPS.length - 1 && (
              <div className={done ? 'imp-step__line is-done' : 'imp-step__line'} />
            )}
          </div>
        );
      })}
    </div>
  );
});

export const ImportProgressPanel = memo(function ImportProgressPanel() {
  const t = useT();
  const s = useSlice(
    'import.state',
    (state): ProgSnap => {
      const stage = state?.stage ?? null;
      const saving = stage === 'saving';
      return {
        stage,
        current: saving ? (state?.save_done ?? 0) : (state?.progress?.current ?? 0),
        total: saving ? (state?.save_total ?? 0) : (state?.progress?.total ?? 0),
        found: state?.found_count ?? 0,
        missed: state?.missed_count ?? 0,
        partial: state?.progress?.partial ?? false,
        hasProgress: Boolean(state?.progress),
        etaMs: state?.progress?.eta_ms ?? null,
      };
    },
    sameProg,
  );

  if (!s.stage) return null;

  const active =
    s.stage === 'done' ? STEPS.length : STEPS.indexOf(s.stage as Exclude<ImportStage, 'done'>);
  const indeterminate = s.stage === 'reading' && s.total === 0;
  const pct =
    s.stage === 'review' || s.stage === 'done'
      ? 100
      : s.total > 0
        ? (s.current / s.total) * 100
        : 0;
  const eta = s.stage === 'matching' ? s.etaMs : null;

  return (
    <ProfileScope id="import-progress">
      <div className="imp-prog">
        <Steps active={active} />
        <ImportBar pct={pct} indeterminate={indeterminate} />
        <div className="imp-prog__meta">
          <span className="imp-mono">
            {s.total > 0 && `${s.current} / ${s.total}`}
            {eta !== null && <span className="imp-prog__eta">~{formatEta(eta)}</span>}
          </span>
          {s.hasProgress && s.stage !== 'reading' && (
            <span className="imp-prog__counts">
              <span className="is-ok">
                {t('impFound')}: {s.found}
              </span>
              <span className="is-bad">
                {t('impNotFound')}: {s.missed}
              </span>
            </span>
          )}
        </div>
        {s.partial && <p className="imp-prog__partial">{t('impPartialSource')}</p>}
      </div>
    </ProfileScope>
  );
});
