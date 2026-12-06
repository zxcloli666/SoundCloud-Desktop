import { memo, useEffect, useRef, useState } from 'react';
import { rpc } from '../core';
import type { ImportSourceKind } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { Button } from '../ui';

const SOURCES: ReadonlyArray<{ id: ImportSourceKind; label: MessageKey }> = [
  { id: 'spotify', label: 'impSourceSpotify' },
  { id: 'youtube', label: 'impSourceYoutube' },
  { id: 'yandex', label: 'impSourceYandex' },
];

export const ImportLinkTab = memo(function ImportLinkTab({ initialUrl }: { initialUrl: string }) {
  const t = useT();
  const [url, setUrl] = useState(initialUrl);
  const [detected, setDetected] = useState<ImportSourceKind | null>(null);
  const seqRef = useRef(0);

  useEffect(() => {
    setUrl(initialUrl);
  }, [initialUrl]);

  useEffect(() => {
    const seq = ++seqRef.current;
    const trimmed = url.trim();
    if (!trimmed) {
      setDetected(null);
      return;
    }
    void rpc('import.detect', { input: trimmed }).then(
      (source) => {
        if (seqRef.current === seq) setDetected(source);
      },
      () => {
        if (seqRef.current === seq) setDetected(null);
      },
    );
  }, [url]);

  const unknown = url.trim() !== '' && detected === null;

  const start = () => {
    if (!detected) return;
    void rpc('import.start', { kind: 'link', url: url.trim() }).catch(() => {});
  };

  return (
    <div className="imp-tab-body">
      <input
        type="text"
        value={url}
        onChange={(e) => setUrl(e.target.value)}
        placeholder={t('impLinkPlaceholder')}
        className="imp-input"
      />
      <div className="imp-sources">
        {SOURCES.map(({ id, label }) => (
          <span
            key={id}
            className={
              detected === id
                ? 'imp-source-pill is-hit'
                : unknown
                  ? 'imp-source-pill is-bad'
                  : 'imp-source-pill'
            }
          >
            {t(label)}
          </span>
        ))}
      </div>
      {unknown && <p className="imp-err-inline">{t('impUnknownLink')}</p>}
      <p className="imp-hint">{t('impLimitHint')}</p>
      <div className="imp-form-foot">
        <Button variant="primary" size="md" disabled={!detected} onClick={start}>
          {t('impStart')}
        </Button>
      </div>
    </div>
  );
});
