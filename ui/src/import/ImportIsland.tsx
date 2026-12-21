import { memo } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../core';
import type { ImportKind, ImportPhase, ImportStage } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { CheckIcon, CloseIcon, LoaderIcon } from '../ui';
import { ImportBar } from './ImportBar';
import { ImportSourceIcon } from './ImportSourceIcon';
import { formatEta, STAGE_KEY } from './importFormat';
import './ImportIsland.css';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

type IslandSnap = {
  phase: ImportPhase;
  stage: ImportStage | null;
  kind: ImportKind | null;
  title: string;
  current: number;
  total: number;
  found: number;
  missed: number;
  etaMs: number | null;
  open: boolean;
};

const sameIsland = (a: IslandSnap | null, b: IslandSnap | null) =>
  a === b ||
  (Boolean(a && b) &&
    a!.phase === b!.phase &&
    a!.stage === b!.stage &&
    a!.kind === b!.kind &&
    a!.title === b!.title &&
    a!.current === b!.current &&
    a!.total === b!.total &&
    a!.found === b!.found &&
    a!.missed === b!.missed &&
    a!.etaMs === b!.etaMs &&
    a!.open === b!.open);

export const ImportIsland = memo(function ImportIsland() {
  const t = useT();
  const perf = useSlice('themes.look', (v) => v?.perf_mode ?? 'beauty');
  const s = useSlice(
    'import.state',
    (state): IslandSnap | null => {
      if (!state?.stage || state.dialog_open || state.phase === 'idle') return null;
      const total = state.phase === 'saving' ? state.save_total : (state.progress?.total ?? 0);
      if (state.phase === 'error' && total === 0) return null;
      return {
        phase: state.phase,
        stage: state.stage,
        kind: state.kind,
        title: state.title || state.progress?.title || '',
        current: state.phase === 'saving' ? state.save_done : (state.progress?.current ?? 0),
        total,
        found: state.found_count,
        missed: state.missed_count,
        etaMs: state.progress?.eta_ms ?? null,
        open: state.dialog_open,
      };
    },
    sameIsland,
  );

  if (!s?.stage) return null;

  const working = s.phase === 'running' || s.phase === 'stopping' || s.phase === 'saving';
  const counted = s.total > 0 || !working;
  const pct = s.total > 0 && working ? (s.current / s.total) * 100 : 100;
  const eta = s.stage === 'matching' ? s.etaMs : null;

  return createPortal(
    <ProfileScope id="import-island">
      <div className="imp-island-wrap">
        <div className={perf === 'light' ? 'imp-island is-solid' : 'imp-island'}>
          <div className="imp-island__hairline" aria-hidden="true" />
          <button
            type="button"
            onClick={() => void rpc('import.open_dialog', null).catch(() => {})}
            aria-label={t('impOpenView')}
            className="imp-island__btn"
          >
            <span className="imp-island__ico">
              {working ? (
                <LoaderIcon size={16} className="sw-spin" />
              ) : s.stage === 'done' ? (
                <CheckIcon size={16} />
              ) : (
                <ImportSourceIcon kind={s.kind} />
              )}
            </span>
            <span className="imp-island__body">
              <span className="imp-island__top">
                <span className="imp-island__title">
                  {t(STAGE_KEY[s.stage])}
                  {s.title && <span className="imp-island__sub"> · {s.title}</span>}
                </span>
                {s.total > 0 && (
                  <span className="imp-mono imp-island__frac">
                    {s.current}/{s.total}
                  </span>
                )}
              </span>
              <ImportBar pct={pct} indeterminate={!counted} size="sm" />
              {counted && (
                <span className="imp-island__stats">
                  <span className="is-ok" title={t('impFound')}>
                    <CheckIcon size={11} />
                    {s.found}
                  </span>
                  <span className="is-bad" title={t('impNotFound')}>
                    <CloseIcon size={9} />
                    {s.missed}
                  </span>
                  {eta !== null && <span className="imp-island__eta">~{formatEta(eta)}</span>}
                </span>
              )}
            </span>
          </button>
          {s.phase === 'done' && (
            <button
              type="button"
              onClick={() => void rpc('import.discard').catch(() => {})}
              aria-label={t('close')}
              className="imp-island__close"
            >
              <CloseIcon size={12} />
            </button>
          )}
        </div>
      </div>
    </ProfileScope>,
    portalRoot(),
  );
});
