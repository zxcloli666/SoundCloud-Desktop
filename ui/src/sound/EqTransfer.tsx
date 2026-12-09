import { type FormEvent, memo, useEffect, useState } from 'react';
import { RpcFailure, rpc, useSlice } from '../core';
import type { EqFileFormat, EqImported } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  CheckIcon,
  Chip,
  CloseIcon,
  CopyIcon,
  FileDownIcon,
  FolderOpenIcon,
  IconButton,
  TriangleAlertIcon,
} from '../ui';

const FLASH_MS = 2000;
const FORMATS: ReadonlyArray<EqFileFormat> = ['apo', 'graphic'];

function CloseButton({ onClick }: { onClick: () => void }) {
  const t = useT();
  return (
    <IconButton
      variant="ghost"
      size="sm"
      round
      title={t('cancel')}
      aria-label={t('cancel')}
      icon={<CloseIcon size={13} />}
      onClick={onClick}
    />
  );
}

const ImportReport = memo(function ImportReport({ result }: { result: EqImported }) {
  const t = useT();
  return (
    <>
      <span className="sound-note" data-tone="ok">
        <CheckIcon size={11} />
        {t('sndEqImportUsed', { count: result.used })}
      </span>
      {result.deviation >= 0.5 && (
        <span
          className="sound-note"
          data-tone={result.deviation >= 2 ? 'warn' : undefined}
          title={t('sndEqImportDeviationHint')}
        >
          {t('sndEqImportDeviation', { value: result.deviation.toFixed(1) })}
        </span>
      )}
      {result.skipped.length > 0 && (
        <span className="sound-note" data-tone="warn" title={result.skipped.join('\n')}>
          <TriangleAlertIcon size={11} />
          {t('sndEqImportSkipped', { count: result.skipped.length })}
        </span>
      )}
    </>
  );
});

export const EqImportForm = memo(function EqImportForm({ onDone }: { onDone: () => void }) {
  const t = useT();
  const [text, setText] = useState('');
  const [result, setResult] = useState<EqImported | null>(null);
  const [failure, setFailure] = useState<'empty' | 'unreadable' | null>(null);

  const run = (request: Promise<EqImported | null>) => {
    request
      .then((found) => {
        if (!found) return;
        setResult(found);
        setFailure(null);
      })
      .catch((error: unknown) => {
        setResult(null);
        setFailure(
          error instanceof RpcFailure && error.code === 'no_filters' ? 'empty' : 'unreadable',
        );
      });
  };

  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (text.trim()) run(rpc('sound.import_eq', { text }));
  };

  return (
    <form data-ui="sound-eq-transfer" className="sound-transfer" onSubmit={submit}>
      <textarea
        autoFocus
        value={text}
        spellCheck={false}
        placeholder={t('sndEqImportPlaceholder')}
        aria-label={t('sndEqImport')}
        className="sound-field sound-field--text"
        onChange={(event) => setText(event.target.value)}
      />
      <div className="sound-transfer__row">
        <Chip
          className="snd-chip"
          icon={<FolderOpenIcon size={13} />}
          label={t('sndEqImportFile')}
          onClick={() => run(rpc('sound.import_eq_pick', {}))}
        />
        {result && <ImportReport result={result} />}
        {failure && (
          <span className="sound-note" data-tone="bad">
            <TriangleAlertIcon size={11} />
            {t(failure === 'empty' ? 'sndEqImportFailed' : 'sndEqReadFailed')}
          </span>
        )}
        <span className="sound-col__gap" />
        <IconButton
          type="submit"
          variant="primary"
          size="sm"
          round
          disabled={!text.trim()}
          title={t('sndEqApply')}
          aria-label={t('sndEqApply')}
          icon={<CheckIcon size={14} />}
        />
        <CloseButton onClick={onDone} />
      </div>
    </form>
  );
});

export const EqExportForm = memo(function EqExportForm({ onDone }: { onDone: () => void }) {
  const t = useT();
  const shape = useSlice('sound.eq', (s) => (s ? `${s.gains.join(' ')} ${s.preamp}` : ''));
  const [format, setFormat] = useState<EqFileFormat>('apo');
  const [text, setText] = useState('');
  const [done, setDone] = useState<'copy' | 'save' | null>(null);

  useEffect(() => {
    if (!shape) return;
    let alive = true;
    void rpc('sound.export_eq', { format })
      .then((value) => {
        if (alive) setText(value);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [format, shape]);

  useEffect(() => {
    if (!done) return;
    const timer = window.setTimeout(() => setDone(null), FLASH_MS);
    return () => window.clearTimeout(timer);
  }, [done]);

  const copy = () => {
    void navigator.clipboard
      .writeText(text)
      .then(() => setDone('copy'))
      .catch(() => {});
  };

  const save = () => {
    void rpc('sound.save_eq_pick', { format })
      .then((saved) => {
        if (saved) setDone('save');
      })
      .catch(() => {});
  };

  return (
    <div data-ui="sound-eq-transfer" className="sound-transfer">
      <textarea
        readOnly
        value={text}
        aria-label={t('sndEqExport')}
        className="sound-field sound-field--text"
      />
      <div className="sound-transfer__row">
        {FORMATS.map((value) => (
          <Chip
            key={value}
            className="snd-chip"
            active={format === value}
            aria-pressed={format === value}
            label={t(value === 'apo' ? 'sndEqFormatApo' : 'sndEqFormatGraphic')}
            onClick={() => setFormat(value)}
          />
        ))}
        <span className="sound-col__gap" />
        <IconButton
          variant="ghost"
          size="sm"
          round
          disabled={!text}
          title={t('sndEqCopy')}
          aria-label={t('sndEqCopy')}
          icon={done === 'copy' ? <CheckIcon size={14} /> : <CopyIcon size={14} />}
          onClick={copy}
        />
        <IconButton
          variant="ghost"
          size="sm"
          round
          disabled={!text}
          title={t('sndEqSaveFile')}
          aria-label={t('sndEqSaveFile')}
          icon={done === 'save' ? <CheckIcon size={14} /> : <FileDownIcon size={14} />}
          onClick={save}
        />
        <CloseButton onClick={onDone} />
      </div>
    </div>
  );
});
