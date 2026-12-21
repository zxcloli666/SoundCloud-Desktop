import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { ImportFailure, ImportKind, ImportPhase } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { Button, Modal } from '../ui';
import { ImportDestination } from './ImportDestination';
import { ImportDone } from './ImportDone';
import { ImportErrorCard } from './ImportErrorCard';
import { ImportForm } from './ImportForm';
import { ImportHistory } from './ImportHistory';
import { ImportProgressPanel } from './ImportProgressPanel';
import { ImportRows } from './ImportRows';
import { ImportSourceIcon } from './ImportSourceIcon';
import './ImportDialog.css';

type HeaderSnap = {
  phase: ImportPhase;
  kind: ImportKind | null;
  title: string;
};

const sameHeader = (a: HeaderSnap, b: HeaderSnap) =>
  a.phase === b.phase && a.kind === b.kind && a.title === b.title;

type FooterSnap = {
  phase: ImportPhase;
  foundCount: number;
};

const sameFooter = (a: FooterSnap, b: FooterSnap) =>
  a.phase === b.phase && a.foundCount === b.foundCount;

const sameFailure = (a: ImportFailure | null, b: ImportFailure | null) =>
  a === b ||
  (Boolean(a && b) && a!.code === b!.code && a!.action === b!.action && a!.status === b!.status);

const ImportDialogFooter = memo(function ImportDialogFooter({ onClose }: { onClose: () => void }) {
  const t = useT();
  const snap = useSlice(
    'import.state',
    (s): FooterSnap => ({
      phase: s?.phase ?? 'idle',
      foundCount: s?.found_count ?? 0,
    }),
    sameFooter,
  );
  const running = snap.phase === 'running' || snap.phase === 'stopping';

  return (
    <ProfileScope id="import-footer">
      <div className="imp-foot">
        {running && (
          <>
            <Button variant="ghost" size="md" onClick={onClose}>
              {t('impHide')}
            </Button>
            <Button
              variant="warn"
              size="md"
              disabled={snap.phase === 'stopping'}
              onClick={() => void rpc('import.stop').catch(() => {})}
            >
              {t('impStop')}
            </Button>
          </>
        )}
        {snap.phase === 'review' && (
          <>
            <Button
              variant="ghost"
              size="md"
              onClick={() => void rpc('import.discard').catch(() => {})}
            >
              {t('impDiscard')}
            </Button>
            <Button
              variant="primary"
              size="md"
              disabled={snap.foundCount === 0}
              onClick={() => void rpc('import.save').catch(() => {})}
            >
              {t('impSave', { count: snap.foundCount })}
            </Button>
          </>
        )}
        {snap.phase === 'saving' && (
          <Button variant="ghost" size="md" onClick={onClose}>
            {t('impHide')}
          </Button>
        )}
      </div>
    </ProfileScope>
  );
});

const ImportDialogError = memo(function ImportDialogError() {
  const failure = useSlice('import.state', (s) => s?.failure ?? null, sameFailure);
  if (!failure) return null;
  return <ImportErrorCard failure={failure} />;
});

export const ImportDialog = memo(function ImportDialog() {
  const t = useT();
  const open = useSlice('import.state', (s) => s?.dialog_open ?? false);
  const head = useSlice(
    'import.state',
    (s): HeaderSnap => ({
      phase: s?.phase ?? 'idle',
      kind: s?.kind ?? null,
      title: s?.title ?? '',
    }),
    sameHeader,
  );

  const close = useCallback(() => {
    void rpc('import.close_dialog').catch(() => {});
  }, []);

  const form = head.phase === 'idle' || head.phase === 'error';
  const session = !form;
  const showFooter = session && head.phase !== 'done';

  return (
    <ProfileScope id="import-dialog">
      <Modal
        open={open}
        icon={session && head.kind ? <ImportSourceIcon kind={head.kind} /> : undefined}
        title={session && head.title ? head.title : t('impTitle')}
        closeLabel={t('close')}
        onClose={close}
        footer={showFooter ? <ImportDialogFooter onClose={close} /> : undefined}
        width={620}
      >
        <div className="imp-dialog-body">
          {form && (
            <>
              <ImportDialogError />
              <ImportForm />
              <ImportHistory />
            </>
          )}
          {session && head.phase !== 'done' && (
            <>
              <ImportProgressPanel />
              <ImportDialogError />
              <ImportRows editable={head.phase === 'review'} />
              {head.phase === 'review' && <ImportDestination />}
            </>
          )}
          {head.phase === 'done' && (
            <>
              <ImportProgressPanel />
              <ImportDone />
            </>
          )}
        </div>
      </Modal>
    </ProfileScope>
  );
});
