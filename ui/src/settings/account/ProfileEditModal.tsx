import { type ChangeEvent, memo, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { Avatar, imageProxyUrl, Modal, SafeImg, UserIcon } from '../../ui';
import { SettingsButton } from '../primitives';
import './ProfileEditModal.css';

function fileToBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const result = typeof reader.result === 'string' ? reader.result : '';
      resolve(result);
    };
    reader.onerror = () => reject(new Error('read failed'));
    reader.readAsDataURL(file);
  });
}

export const ProfileEditModal = memo(function ProfileEditModal({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const t = useT();
  const account = useSlice('auth.account', (a) => a);
  const user = useSlice('auth.session', (s) => s?.user ?? null);

  const [username, setUsername] = useState('');
  const [handle, setHandle] = useState('');
  const [saving, setSaving] = useState(false);
  const [uploading, setUploading] = useState<'avatar' | 'banner' | null>(null);
  const [error, setError] = useState<string | null>(null);

  const avatarInput = useRef<HTMLInputElement>(null);
  const bannerInput = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (!open) return;
    setUsername(account?.username || user?.username || '');
    setHandle(account?.handle || '');
    setError(null);
  }, [open, account?.username, account?.handle, user?.username]);

  const avatarUrl = account?.avatar_url ?? user?.avatar_url ?? null;
  const bannerUrl = account?.banner_url ?? user?.banner_url ?? null;
  const bannerSrc = imageProxyUrl(bannerUrl, 't500x500');
  const scConnected = account?.sc_connected ?? false;
  const hasMobile = account?.has_mobile_access ?? false;

  const onPickAvatar = async (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    event.target.value = '';
    if (!file) return;
    setUploading('avatar');
    setError(null);
    try {
      const data_base64 = await fileToBase64(file);
      await rpc('auth.upload_avatar', { data_base64 });
    } catch (err) {
      setError(err instanceof Error ? err.message : t('accEditUploadErr'));
    } finally {
      setUploading(null);
    }
  };

  const onPickBanner = async (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    event.target.value = '';
    if (!file) return;
    setUploading('banner');
    setError(null);
    try {
      const data_base64 = await fileToBase64(file);
      await rpc('auth.upload_banner', { data_base64 });
    } catch (err) {
      setError(err instanceof Error ? err.message : t('accEditUploadErr'));
    } finally {
      setUploading(null);
    }
  };

  const onClearBanner = async () => {
    setUploading('banner');
    setError(null);
    try {
      await rpc('auth.clear_banner');
    } catch (err) {
      setError(err instanceof Error ? err.message : t('accEditUploadErr'));
    } finally {
      setUploading(null);
    }
  };

  const onSave = async () => {
    const nextName = username.trim();
    const nextHandle = handle.trim().replace(/^@/, '');
    if (!nextName) {
      setError(t('accEditNameRequired'));
      return;
    }
    setSaving(true);
    setError(null);
    try {
      await rpc('auth.update_profile', {
        username: nextName,
        handle: nextHandle || null,
      });
      onClose();
    } catch (err) {
      setError(err instanceof Error ? err.message : t('accEditSaveErr'));
    } finally {
      setSaving(false);
    }
  };

  return (
    <Modal
      open={open}
      icon={<UserIcon size={17} />}
      title={t('accEditTitle')}
      closeLabel={t('close')}
      onClose={onClose}
      width={440}
    >
      <div className="pe-wrap" data-ui="profile-edit-modal">
        <input
          ref={avatarInput}
          type="file"
          accept="image/jpeg,image/png,image/webp"
          hidden
          onChange={(e) => void onPickAvatar(e)}
        />
        <input
          ref={bannerInput}
          type="file"
          accept="image/jpeg,image/png,image/webp"
          hidden
          onChange={(e) => void onPickBanner(e)}
        />

        <div className="pe-preview">
          <div style={{ position: 'relative' }}>
            <button
              type="button"
              className="pe-banner"
              disabled={uploading !== null}
              onClick={() => bannerInput.current?.click()}
            >
              {bannerSrc && <SafeImg src={bannerSrc} alt="" />}
              <span className="pe-banner__overlay">
                {uploading === 'banner' ? t('accEditUploading') : t('accEditBanner')}
              </span>
            </button>
            {bannerUrl && (
              <button
                type="button"
                className="pe-banner__clear"
                disabled={uploading !== null}
                onClick={() => void onClearBanner()}
              >
                {t('accEditClearBanner')}
              </button>
            )}
          </div>
          <div className="pe-identity">
            <button
              type="button"
              className="pe-avatar-btn"
              disabled={uploading !== null}
              onClick={() => avatarInput.current?.click()}
            >
              <Avatar src={avatarUrl} alt={username || 'User'} size={58} />
              <span className="pe-avatar-btn__overlay">
                {uploading === 'avatar' ? '...' : t('accEditAvatar')}
              </span>
            </button>
            <div className="pe-name-preview">
              <div className="pe-name-preview__main">{username || user?.username}</div>
              {handle && <div className="pe-name-preview__sub">@{handle.replace(/^@/, '')}</div>}
            </div>
          </div>
        </div>

        <div className="pe-field">
          <label className="pe-label" htmlFor="pe-username">
            {t('accEditDisplayName')}
          </label>
          <input
            id="pe-username"
            className="pe-input"
            maxLength={40}
            value={username}
            onChange={(e) => setUsername(e.target.value)}
          />
        </div>

        <div className="pe-field">
          <label className="pe-label" htmlFor="pe-handle">
            {t('accEditHandle')}
          </label>
          <input
            id="pe-handle"
            className="pe-input"
            maxLength={30}
            placeholder="username"
            value={handle}
            onChange={(e) => setHandle(e.target.value)}
          />
        </div>

        <p className="pe-note">
          {scConnected
            ? hasMobile
              ? t('accEditSyncMobileOn')
              : t('accEditSyncMobileOff')
            : t('accEditSyncCloud')}
        </p>

        {error && <p className="pe-err">{error}</p>}

        <div className="pe-actions">
          <SettingsButton label={t('cancel')} onClick={onClose} />
          <SettingsButton
            tone="accent"
            disabled={saving || uploading !== null}
            label={saving ? t('accEditSaving') : t('plSave')}
            onClick={() => void onSave()}
          />
        </div>
      </div>
    </Modal>
  );
});
