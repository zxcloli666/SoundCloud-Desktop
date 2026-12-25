import { memo, useState } from 'react';
import { ProviderGlyph } from '../../auth/ProviderGlyphs';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { Avatar, Modal } from '../../ui';
import { SettingsButton } from '../primitives';
import './SoundCloudMergeDialog.css';

export const SoundCloudMergeDialog = memo(function SoundCloudMergeDialog() {
  const t = useT();
  const state = useSlice('login.provider', (p) => p);
  const [mode, setMode] = useState<'merge_both' | 'pull_only'>('merge_both');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const phase = state?.phase ?? 'idle';
  const open = phase === 'merge_pending' || phase === 'conflict';
  if (!open || !state) return null;

  const close = () => {
    setError(null);
    void rpc('login.provider_cancel').catch(() => {});
  };

  if (phase === 'conflict' && state.conflict) {
    return (
      <Modal
        open
        icon={<ProviderGlyph provider={state.conflict.provider} size={17} />}
        title={t('accConflictTitle')}
        closeLabel={t('close')}
        onClose={close}
        width={420}
      >
        <div className="mg-wrap" data-ui="provider-conflict-dialog">
          <div className="mg-account">
            <Avatar
              src={state.conflict.existing_avatar_url}
              alt={state.conflict.existing_username || 'Account'}
              size={40}
            />
            <div>
              <div className="mg-account__name">
                {state.conflict.existing_username || state.conflict.existing_owner_user_id}
              </div>
              <div className="mg-account__sub">{t('accConflictDesc')}</div>
            </div>
          </div>
          <div className="mg-actions">
            <SettingsButton tone="accent" label={t('close')} onClick={close} />
          </div>
        </div>
      </Modal>
    );
  }

  const merge = state.merge;
  const requestId = state.login_request_id;
  if (!merge || !requestId) return null;

  const confirm = async () => {
    setBusy(true);
    setError(null);
    try {
      await rpc('link.complete_soundcloud_merge', {
        login_request_id: requestId,
        mode,
      });
    } catch (err) {
      setError(err instanceof Error ? err.message : t('accMergeErr'));
    } finally {
      setBusy(false);
    }
  };

  const hasLocal =
    merge.local_likes > 0 ||
    merge.local_playlists > 0 ||
    merge.local_followings > 0 ||
    merge.local_comments > 0;

  return (
    <Modal
      open
      icon={<ProviderGlyph provider="soundcloud" size={17} />}
      title={t('accMergeTitle')}
      closeLabel={t('close')}
      onClose={close}
      width={460}
    >
      <div className="mg-wrap" data-ui="sc-merge-dialog">
        <div className="mg-account">
          <Avatar src={merge.sc_avatar_url} alt={merge.sc_username} size={40} />
          <div>
            <div className="mg-account__name">{merge.sc_username}</div>
            <div className="mg-account__sub">SoundCloud</div>
          </div>
        </div>

        {hasLocal && (
          <div className="mg-stats">
            {merge.local_likes > 0 && (
              <span className="mg-stat">
                {t('accMergeStatLikes', { count: merge.local_likes })}
              </span>
            )}
            {merge.local_playlists > 0 && (
              <span className="mg-stat">
                {t('accMergeStatPlaylists', { count: merge.local_playlists })}
              </span>
            )}
            {merge.local_followings > 0 && (
              <span className="mg-stat">
                {t('accMergeStatFollowings', { count: merge.local_followings })}
              </span>
            )}
            {merge.local_comments > 0 && (
              <span className="mg-stat">
                {t('accMergeStatComments', { count: merge.local_comments })}
              </span>
            )}
          </div>
        )}

        <div className="mg-options" role="radiogroup">
          <button
            type="button"
            role="radio"
            aria-checked={mode === 'merge_both'}
            className="mg-opt"
            onClick={() => setMode('merge_both')}
          >
            <div className="mg-opt__title">{t('accMergeBothTitle')}</div>
            <div className="mg-opt__desc">{t('accMergeBothDesc')}</div>
          </button>

          <button
            type="button"
            role="radio"
            aria-checked={mode === 'pull_only'}
            className="mg-opt"
            onClick={() => setMode('pull_only')}
          >
            <div className="mg-opt__title">{t('accMergePullTitle')}</div>
            <div className="mg-opt__desc">{t('accMergePullDesc')}</div>
          </button>
        </div>

        {error && <p className="pe-err">{error}</p>}

        <div className="mg-actions">
          <SettingsButton label={t('cancel')} onClick={close} />
          <SettingsButton
            tone="accent"
            disabled={busy}
            label={busy ? t('accMergeBusy') : t('accScConnectBtn')}
            onClick={() => void confirm()}
          />
        </div>
      </div>
    </Modal>
  );
});
