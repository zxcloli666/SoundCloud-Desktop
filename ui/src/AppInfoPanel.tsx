import { useEffect, useState } from 'react';
import { rpc } from './core';
import type { AppInfo } from './core/gen/rpc';

export function AppInfoPanel() {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    rpc('app.info').then(setInfo, (failure: Error) => setError(failure.message));
  }, []);

  if (error) return <p className="failure">{error}</p>;
  if (!info) return null;
  return (
    <dl className="info">
      <dt>version</dt>
      <dd>{info.version}</dd>
      <dt>os</dt>
      <dd>{info.os}</dd>
      <dt>arch</dt>
      <dd>{info.arch}</dd>
    </dl>
  );
}
