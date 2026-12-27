import { memo, useState } from 'react';
import { ProviderGlyph } from '../../auth/ProviderGlyphs';
import { rpc } from '../../core';
import type { ConflictPreviewView } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { Avatar, Modal } from '../../ui';
import { SettingsButton } from '../primitives';

const BLOCKER_KEYS: Record<string, MessageKey> = {
  star: 'accConflictBlockerStar',
  chats: 'accConflictBlockerChats',
  tags: 'accConflictBlockerTags',
  soundcloud: 'accConflictBlockerSoundCloud',
};

export const ProviderConflictDialog = memo(function ProviderConflictDialog({
  conflict,
  requestId,
  onClose,
}: {
  conflict: ConflictPreviewView;
  requestId: string | null;
  onClose: () => void;
}) {
  const t = useT();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const action = conflict.action;
  const canResolve = action === 'claim_provider' || action === 'switch_to_existing';
  const desc =
    action === 'claim_provider'
      ? t('accConflictClaimDesc')
      : action === 'switch_to_existing'
        ? t('accConflictSwitchDesc')
        : t('accConflictDesc');
  const confirmLabel =
    action === 'claim_provider' ? t('accConflictClaimBtn') : t('accConflictSwitchBtn');

  const resolve = async () => {
    if (!requestId) return;
    setBusy(true);
    setError(null);
    try {
      await rpc('link.resolve_provider_conflict', { login_request_id: requestId });
    } catch (err) {
      setError(err instanceof Error ? err.message : t('accConflictResolveErr'));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal
      open
      icon={<ProviderGlyph provider={conflict.provider} size={17} />}
      title={t('accConflictTitle')}
      closeLabel={t('close')}
      onClose={onClose}
      width={440}
    >
      <div className="mg-wrap" data-ui="provider-conflict-dialog" data-action={action}>
        <div className="mg-account">
          <Avatar
            src={conflict.existing_avatar_url}
            alt={conflict.existing_username || 'Account'}
            size={40}
          />
          <div>
            <div className="mg-account__name">
              {conflict.existing_username || conflict.existing_owner_user_id}
            </div>
            <div className="mg-account__sub">{desc}</div>
          </div>
        </div>

        {!canResolve && conflict.blockers.length > 0 && (
          <div className="mg-blockers" data-ui="provider-conflict-blockers">
            <span className="mg-blockers__label">{t('accConflictBlockersLabel')}</span>
            <div className="mg-stats">
              {conflict.blockers.map((blocker) => {
                const key = BLOCKER_KEYS[blocker];
                return (
                  <span key={blocker} className="mg-stat">
                    {key ? t(key) : blocker}
                  </span>
                );
              })}
            </div>
          </div>
        )}

        {error && <p className="mg-err">{error}</p>}

        <div className="mg-actions">
          {canResolve ? (
            <>
              <SettingsButton label={t('cancel')} disabled={busy} onClick={onClose} />
              <SettingsButton
                tone="accent"
                disabled={busy || !requestId}
                label={busy ? t('accConflictResolving') : confirmLabel}
                onClick={() => void resolve()}
              />
            </>
          ) : (
            <SettingsButton tone="accent" label={t('close')} onClick={onClose} />
          )}
        </div>
      </div>
    </Modal>
  );
});
