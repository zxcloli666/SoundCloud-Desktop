import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { ObsTheme } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { AlertCircleIcon, CheckIcon } from '../../ui';
import { SettingsBlock, SettingsButton, SettingsChip, SettingsRow } from '../primitives';

export function buildOverlayUrl(
  port: number,
  theme: ObsTheme,
  progress: boolean,
  hidePaused: boolean,
  lang: string,
  scale?: number,
): string {
  const params = new URLSearchParams({ theme, lang });
  if (!progress) params.set('progress', '0');
  if (hidePaused) params.set('hide', 'paused');
  if (scale !== undefined) params.set('scale', String(scale));
  return `http://127.0.0.1:${port}/overlay?${params.toString()}`;
}

export const CopyRow = memo(function CopyRow({ label, value }: { label?: string; value: string }) {
  const t = useT();
  const [copied, setCopied] = useState(false);

  const copy = () => {
    void navigator.clipboard
      ?.writeText(value)
      .then(() => {
        setCopied(true);
        window.setTimeout(() => setCopied(false), 1600);
      })
      .catch(() => {});
  };

  return (
    <div className="set-cmd-row">
      {label && (
        <span className="set-chip" style={{ height: 20, padding: '0 7px', fontSize: 10.5 }}>
          {label}
        </span>
      )}
      <code>{value}</code>
      <SettingsButton
        tone="quiet"
        icon={copied ? <CheckIcon size={12} /> : undefined}
        label={copied ? t('stObsCopied') : t('sndEqCopy')}
        onClick={copy}
      />
    </div>
  );
});

export const ObsHeaderChip = memo(function ObsHeaderChip({
  enabled,
  port,
}: {
  enabled: boolean;
  port: number;
}) {
  const t = useT();
  const running = useSlice('obs.status', (o) => o?.running ?? false);
  const error = useSlice('obs.status', (o) => o?.error ?? null);

  if (!enabled) return null;
  if (error === 'in_use') return <SettingsChip tone="bad">{t('stObsBusy', { port })}</SettingsChip>;
  if (error === 'failed') return <SettingsChip tone="bad">{t('stObsFailed')}</SettingsChip>;
  return (
    <SettingsChip tone={running ? 'ok' : undefined}>
      {running ? `:${port}` : t('stObsOff')}
    </SettingsChip>
  );
});

export const ObsServerSection = memo(function ObsServerSection({
  port,
  theme,
  progress,
  hidePaused,
}: {
  port: number;
  theme: ObsTheme;
  progress: boolean;
  hidePaused: boolean;
}) {
  const t = useT();
  const lang = useLang();
  const running = useSlice('obs.status', (o) => o?.running ?? false);
  const statusPort = useSlice('obs.status', (o) => o?.port ?? 0);
  const error = useSlice('obs.status', (o) => o?.error ?? null);
  const hasTrack = useSlice('player.now', (p) => Boolean(p?.track));

  const live = running && statusPort === port;
  const previewUrl = buildOverlayUrl(port, theme, progress, hidePaused, lang, 0.82);

  return (
    <SettingsBlock>
      <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
        {error === 'in_use' ? (
          <div className="set-notice" data-tone="bad" style={{ margin: 0 }}>
            <span className="set-notice__icon">
              <AlertCircleIcon size={14} />
            </span>
            <span>{t('stObsBusy', { port })}</span>
          </div>
        ) : error === 'failed' ? (
          <div className="set-notice" data-tone="bad" style={{ margin: 0 }}>
            <span className="set-notice__icon">
              <AlertCircleIcon size={14} />
            </span>
            <span>{t('stObsFailed')}</span>
          </div>
        ) : (
          <div className="set-inline-row" style={{ gap: 7 }}>
            <span className="set-dot" data-tone={live ? 'ok' : 'warn'} />
            <span className="set-muted">
              {live ? t('stObsLive', { port }) : t('stObsStarting')}
            </span>
          </div>
        )}

        {live && (
          <div className="set-obs-preview" data-scheme="dark">
            <iframe
              key={previewUrl}
              src={previewUrl}
              title={t('stObsOverlay')}
              style={{ colorScheme: 'normal' }}
            />
            {!hasTrack && <div className="set-obs-empty">{t('stObsPreviewEmpty')}</div>}
            <span className="set-obs-badge">
              <span className="set-dot" style={{ background: '#ff3b30' }} />
              <span>{t('stObsPreviewLive')}</span>
            </span>
          </div>
        )}
      </div>
    </SettingsBlock>
  );
});

export const ObsPortRow = memo(function ObsPortRow({ port }: { port: number }) {
  const t = useT();
  const error = useSlice('obs.status', (o) => o?.error ?? null);
  const [draft, setDraft] = useState(String(port));

  useEffect(() => {
    setDraft(String(port));
  }, [port]);

  const parsed = Number(draft);
  const valid =
    /^\d+$/.test(draft) && Number.isInteger(parsed) && parsed >= 1024 && parsed <= 65535;
  const inUse = error === 'in_use';

  const commit = () => {
    if (valid) {
      if (parsed !== port) {
        void rpc('settings.desktop_patch', { obs_port: parsed }).catch(() => {});
      }
    } else {
      setDraft(String(port));
    }
  };

  return (
    <SettingsRow
      title={t('stObsPort')}
      desc={!valid ? t('stObsPortInvalid') : inUse ? t('stObsBusy', { port }) : undefined}
    >
      <input
        type="text"
        inputMode="numeric"
        maxLength={5}
        value={draft}
        className="set-input set-mono"
        style={{
          width: 96,
          borderColor: !valid || inUse ? 'rgb(var(--bad))' : undefined,
        }}
        onChange={(e) => setDraft(e.target.value.replace(/\D/g, ''))}
        onBlur={commit}
        onKeyDown={(e) => {
          if (e.key === 'Enter') {
            e.currentTarget.blur();
          }
        }}
      />
    </SettingsRow>
  );
});
