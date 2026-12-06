import { memo } from 'react';
import { rpc } from '../core';
import type { ManualUpdate as ManualData, UpdateError } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { AlertCircleIcon, DownloadIcon, InfoCircleIcon, OpenExternalIcon } from '../ui';
import { UpdateCommands } from './UpdateCommands';

const MB = 1024 * 1024;

const HINT_MAP: Record<string, MessageKey> = {
  'update.hintInstaller': 'upHintInstaller',
  'update.hintMac': 'upHintMac',
  'update.hintPortable': 'upHintPortable',
  'update.hintAppImage': 'upHintAppImage',
  'update.hintDeb': 'upHintDeb',
  'update.hintRpm': 'upHintRpm',
  'update.hintAur': 'upHintAur',
  'update.hintFlatpak': 'upHintFlatpak',
  'update.hintSource': 'upHintSource',
};

const ERROR_MAP: Record<UpdateError, MessageKey> = {
  network: 'upErrNetwork',
  manifest: 'upErrManifest',
  signature: 'upErrSignature',
  install: 'upInstallFailed',
};

export const ManualUpdate = memo(function ManualUpdate({
  manual,
  notice,
  errorKind,
  onDismiss,
}: {
  manual: ManualData;
  notice?: 'stalled' | null;
  errorKind?: UpdateError | null;
  onDismiss: () => void;
}) {
  const t = useT();
  const asset = manual.download;
  const target = asset ? asset.url : manual.downloads;
  const hintKey = HINT_MAP[manual.hint];
  const noticeKey = errorKind ? ERROR_MAP[errorKind] : notice === 'stalled' ? 'upStalled' : null;

  return (
    <div className="up-pad">
      {noticeKey && (
        <div className="up-notice">
          <span style={{ flexShrink: 0, marginTop: 1 }}>
            <AlertCircleIcon size={14} />
          </span>
          <p className="up-notice__text">{t(noticeKey)}</p>
        </div>
      )}

      {hintKey && (
        <div className="up-info">
          <span className="up-info__ic">
            <InfoCircleIcon size={14} />
          </span>
          <div className="up-info__body">
            <p className="up-info__hint">{t(hintKey)}</p>
            {asset && (
              <p className="up-info__asset" title={asset.name}>
                {asset.name} · {(asset.size / MB).toFixed(0)} MB
              </p>
            )}
            {manual.commands.length > 0 && <UpdateCommands commands={manual.commands} />}
          </div>
        </div>
      )}

      <div className="up-row">
        <button type="button" onClick={onDismiss} className="up-btn-later">
          {t('upLater')}
        </button>
        <button
          type="button"
          onClick={() => void rpc('opener.open_url', { url: target }).catch(() => {})}
          className="up-btn-go"
        >
          {t(asset ? 'upDownload' : 'upAllDownloads')}
          {asset ? <DownloadIcon size={13} /> : <OpenExternalIcon size={13} />}
        </button>
      </div>

      <div className="up-links">
        {manual.page && (
          <button
            type="button"
            onClick={() => void rpc('opener.open_url', { url: manual.page! }).catch(() => {})}
            className="up-link"
          >
            {t('upOpenReleasePage')}
            <OpenExternalIcon size={11} />
          </button>
        )}
        {asset && (
          <button
            type="button"
            onClick={() => void rpc('opener.open_url', { url: manual.downloads }).catch(() => {})}
            className="up-link"
          >
            {t('upAllDownloads')}
            <OpenExternalIcon size={11} />
          </button>
        )}
      </div>
    </div>
  );
});
