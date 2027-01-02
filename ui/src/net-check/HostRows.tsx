import { memo } from 'react';
import { useSlice } from '../core';
import type { NetCheckRow, TargetId, Tone } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  ArrowDownToLineIcon,
  CloseIcon,
  DownloadIcon,
  GlobeIcon,
  LinkIcon,
  LockIcon,
  Skeleton,
  TriangleAlertIcon,
} from '../ui';
import { RouteChips } from './RouteChips';

type Col = 'dns' | 'tcp' | 'tls' | 'http' | 'vol';

const COLS: readonly { id: Col; label: MessageKey }[] = [
  { id: 'dns', label: 'ncColDns' },
  { id: 'tcp', label: 'ncColTcp' },
  { id: 'tls', label: 'ncColTls' },
  { id: 'http', label: 'ncColHttp' },
  { id: 'vol', label: 'ncColVol' },
];

const HOST_LABEL: Record<TargetId, MessageKey> = {
  relay: 'ncHostRelay',
  pro: 'ncHostPro',
  images: 'ncHostImages',
  call: 'ncHostCall',
  sound_cloud: 'ncHostSoundCloud',
  vpn: 'ncHostVpn',
};

function rowSubtitle(row: NetCheckRow): string {
  if (row.id !== 'vpn' || !row.vpn) return row.host;
  const proto = [row.vpn.transport, row.vpn.security].filter(Boolean).join('/');
  const parts = [row.vpn.profile_name, proto].filter(Boolean);
  return parts.length > 0 ? parts.join(' · ') : row.host;
}

function CellIcon({ col, tone }: { col: Col; tone: Exclude<Tone, 'pending'> }) {
  if (tone === 'warn') return <TriangleAlertIcon size={13} />;
  if (tone === 'fail') return <CloseIcon size={13} />;
  switch (col) {
    case 'dns':
      return <GlobeIcon size={13} />;
    case 'tcp':
      return <LinkIcon size={13} />;
    case 'tls':
      return <LockIcon size={13} />;
    case 'http':
      return <ArrowDownToLineIcon size={13} />;
    case 'vol':
      return <DownloadIcon size={13} />;
  }
}

const Cell = memo(function Cell({ col, tone, title }: { col: Col; tone: Tone; title: string }) {
  return (
    <span className="nc-cell" title={title} role="img" aria-label={title}>
      {tone === 'pending' ? (
        <Skeleton width={12} height={12} radius={999} />
      ) : (
        <span className={`nc-tone-${tone}`}>
          <CellIcon col={col} tone={tone} />
        </span>
      )}
    </span>
  );
});

const TargetRow = memo(function TargetRow({ row }: { row: NetCheckRow }) {
  const t = useT();
  const node = row.node ?? row.vpn?.server_name ?? '';
  const subtitle = rowSubtitle(row);
  return (
    <div className="nc-row">
      <div className="nc-row__main">
        <div className="nc-row__info">
          <div className="nc-row__name">{t(HOST_LABEL[row.id], { node }).trim()}</div>
          <div className="nc-row__host" title={row.host}>
            {subtitle}
          </div>
        </div>
        <div className="nc-table__cols">
          {(['dns', 'tcp', 'tls', 'http'] as const).map((col, idx) => (
            <Cell
              key={col}
              col={col}
              tone={row.cells[idx] ?? 'pending'}
              title={row.cell_titles[idx] ?? ''}
            />
          ))}
          <Cell col="vol" tone={row.volume_tone} title={row.volume_title} />
        </div>
        <div className="nc-row__ms">
          <div>{row.total_ms === null ? '-' : t('ncDetailMs', { ms: row.total_ms })}</div>
          {row.speed && <div className="nc-row__speed">{row.speed}</div>}
        </div>
      </div>
      {row.route && <RouteChips route={row.route} />}
    </div>
  );
});

export const HostRows = memo(function HostRows() {
  const t = useT();
  const targets = useSlice('ui.netcheck', (s) => s?.targets ?? []);
  if (targets.length === 0) return null;

  return (
    <div className="nc-table">
      <div className="nc-table__head">
        <span style={{ flex: 1 }} />
        <div className="nc-table__cols">
          {COLS.map((col) => (
            <span key={col.id} className="nc-table__col">
              {t(col.label)}
            </span>
          ))}
        </div>
        <span className="nc-table__ms-col" />
      </div>
      {targets.map((row) => (
        <TargetRow key={`${row.id}:${row.host}`} row={row} />
      ))}
    </div>
  );
});
