import { type ChangeEvent, memo, useRef } from 'react';
import type { CustomFontMetaView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { TrashIcon, UploadIcon } from '../ui';

export const NickCustomFonts = memo(function NickCustomFonts({
  fonts,
  activeFontId,
  uploadName,
  busy,
  onUploadNameChange,
  onFilePick,
  onSelectFont,
  onDeleteFont,
}: {
  fonts: ReadonlyArray<CustomFontMetaView>;
  activeFontId: string | null;
  uploadName: string;
  busy: boolean;
  onUploadNameChange: (value: string) => void;
  onFilePick: (file: File) => void;
  onSelectFont: (id: string) => void;
  onDeleteFont: (id: string) => void;
}) {
  const t = useT();
  const fileRef = useRef<HTMLInputElement | null>(null);

  const handleChange = (e: ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = '';
    if (file) onFilePick(file);
  };

  return (
    <div className="nick-ed__custom">
      <div className="nick-ed__subhead">
        <span>{t('nickCustomFontTitle')}</span>
        <span className="nick-ed__hint">{t('nickCustomFontHint')}</span>
      </div>
      <div className="nick-ed__upload-row">
        <input
          type="text"
          className="nick-ed__name-input"
          placeholder={t('nickCustomFontPh')}
          maxLength={40}
          value={uploadName}
          onChange={(e) => onUploadNameChange(e.target.value)}
        />
        <input
          ref={fileRef}
          type="file"
          accept=".woff2,.ttf,.otf"
          style={{ display: 'none' }}
          onChange={handleChange}
        />
        <button
          type="button"
          className="nick-ed__act-btn"
          disabled={busy}
          onClick={() => fileRef.current?.click()}
        >
          <UploadIcon size={12} />
          <span>{t('nickUploadFont')}</span>
        </button>
      </div>
      {fonts.length > 0 && (
        <div className="nick-ed__custom-list">
          {fonts.map((f) => {
            const active = activeFontId === f.id;
            const statusText =
              f.status === 'approved'
                ? t('nickFontApproved')
                : f.status === 'rejected'
                  ? `${t('nickFontRejected')}${f.reject_reason ? `: ${f.reject_reason}` : ''}`
                  : t('nickFontPending');
            return (
              <div key={f.id} className="nick-ed__custom-item">
                <button
                  type="button"
                  className={active ? 'nick-ed__custom-pick is-active' : 'nick-ed__custom-pick'}
                  disabled={f.status === 'rejected'}
                  onClick={() => onSelectFont(f.id)}
                >
                  <span className="nick-ed__custom-name">{f.name}</span>
                  <span className={`nick-ed__badge nick-ed__badge--${f.status}`}>{statusText}</span>
                </button>
                <button
                  type="button"
                  className="nick-ed__del-btn"
                  aria-label={t('shopClose')}
                  onClick={() => onDeleteFont(f.id)}
                >
                  <TrashIcon size={13} />
                </button>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
});
