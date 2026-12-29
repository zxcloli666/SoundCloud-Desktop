import { memo, useCallback, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type {
  CustomTagStatus,
  PayMethod,
  ShopCustomTagConfig,
  ShopCustomTagSubmission,
} from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import {
  TAG_GRADIENT_PRESET_IDS,
  TAG_GRADIENT_PRESETS,
  TAG_SPECIAL_STYLE_IDS,
} from '../../tags/tagStyles';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { Avatar, CrownIcon, PlusIcon } from '../../ui';
import { formatCatalogPrice, isReservedRoleLabel } from './format';
import './tags-shop-studio.css';
import './tags-shop-submissions.css';

type LookMode = 'preset' | 'custom' | 'special';

const STATUS_KEY: Record<CustomTagStatus, MessageKey> = {
  draft: 'shopCustomStatusDraft',
  pending_review: 'shopCustomStatusPending',
  approved: 'shopCustomStatusApproved',
  rejected: 'shopCustomStatusRejected',
  exhausted: 'shopCustomStatusExhausted',
};

const SubmissionStudio = memo(function SubmissionStudio({
  submission,
  onSubmitted,
}: {
  submission: ShopCustomTagSubmission;
  onSubmitted: () => void;
}) {
  const t = useT();
  const user = useSlice('auth.session', (s) => s?.user ?? null);
  const initialMode: LookMode = submission.style
    ? 'special'
    : submission.gradient?.startsWith('custom:')
      ? 'custom'
      : 'preset';
  const initialColors = submission.gradient?.startsWith('custom:')
    ? submission.gradient.slice('custom:'.length).split(',')
    : ['#38bdf8', '#a855f7'];

  const [label, setLabel] = useState(submission.label ?? '');
  const [mode, setMode] = useState<LookMode>(initialMode);
  const [preset, setPreset] = useState(
    !submission.gradient || submission.gradient.startsWith('custom:')
      ? 'aurora'
      : submission.gradient,
  );
  const [color1, setColor1] = useState(initialColors[0] ?? '#38bdf8');
  const [color2, setColor2] = useState(initialColors[1] ?? '#a855f7');
  const [special, setSpecial] = useState<string>(submission.style ?? 'legendary_gold');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const previewGradient =
    mode === 'preset' ? preset : mode === 'custom' ? `custom:${color1},${color2}` : null;
  const previewStyle = mode === 'special' ? special : null;
  const previewLabel = label.trim() || 'Night Owl';

  const reservedRole = isReservedRoleLabel(label);

  const submit = useCallback(async () => {
    const trimmed = label.trim();
    if (!trimmed || busy) return;
    if (isReservedRoleLabel(trimmed)) {
      setError(t('shopCustomReservedRole'));
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await rpc('ui.tags_custom_submit', {
        id: submission.id,
        label: trimmed,
        gradient: previewGradient,
        style: previewStyle,
      });
      onSubmitted();
    } catch (err) {
      setError(err instanceof Error ? err.message : t('spCheckoutError'));
    } finally {
      setBusy(false);
    }
  }, [busy, label, onSubmitted, previewGradient, previewStyle, submission.id, t]);

  return (
    <div className="ts-studio-card">
      <div className="ts-studio-controls">
        <div className="ts-studio-row">
          <div className="ts-input-wrap">
            <input
              type="text"
              className="ts-input"
              maxLength={24}
              value={label}
              placeholder={t('shopCustomLabelPh')}
              aria-label={t('shopCustomLabel')}
              onChange={(e) => setLabel(e.target.value)}
            />
            <span className="ts-input-count">{label.trim().length}/24</span>
          </div>

          <div className="ts-seg">
            {(['preset', 'custom', 'special'] as const).map((next) => (
              <button
                key={next}
                type="button"
                className={mode === next ? 'ts-seg__btn is-active' : 'ts-seg__btn'}
                onClick={() => setMode(next)}
              >
                {next === 'preset'
                  ? t('shopCustomModePreset')
                  : next === 'custom'
                    ? t('shopCustomModeCustom')
                    : t('shopCustomModeSpecial')}
              </button>
            ))}
          </div>
        </div>

        {mode === 'preset' && (
          <div className="ts-orbs">
            {TAG_GRADIENT_PRESET_IDS.map((id) => {
              const [c1, c2] = TAG_GRADIENT_PRESETS[id] ?? ['#38bdf8', '#a855f7'];
              return (
                <button
                  key={id}
                  type="button"
                  title={id}
                  aria-label={id}
                  className={preset === id ? 'ts-orb is-active' : 'ts-orb'}
                  style={{ background: `linear-gradient(135deg, ${c1}, ${c2})` }}
                  onClick={() => setPreset(id)}
                />
              );
            })}
          </div>
        )}

        {mode === 'custom' && (
          <div className="ts-color-pair">
            <label className="ts-color-pill">
              <input type="color" value={color1} onChange={(e) => setColor1(e.target.value)} />
              <span>{color1}</span>
            </label>
            <label className="ts-color-pill">
              <input type="color" value={color2} onChange={(e) => setColor2(e.target.value)} />
              <span>{color2}</span>
            </label>
          </div>
        )}

        {mode === 'special' && (
          <div className="ts-style-strip">
            {TAG_SPECIAL_STYLE_IDS.map((styleId) => (
              <button
                key={styleId}
                type="button"
                className={special === styleId ? 'ts-style-pick is-active' : 'ts-style-pick'}
                onClick={() => setSpecial(styleId)}
              >
                <CustomTagPill label={previewLabel} style={styleId} compact />
              </button>
            ))}
          </div>
        )}

        {submission.reject_reason && (
          <div className="ts-reject-note">
            {t('shopCustomRejectReason').replace('{reason}', submission.reject_reason)}
          </div>
        )}
        {reservedRole && <div className="ts-error-box">{t('shopCustomReservedRole')}</div>}
        {error && !reservedRole && <div className="ts-error-box">{error}</div>}
      </div>

      <div className="ts-studio-preview">
        <div className="ts-preview-user">
          <Avatar src={user?.avatar_url} alt={user?.username ?? ''} size={36} />
          <div className="ts-preview-meta">
            <span className="ts-preview-name">
              <StyledNick userId={user?.urn} name={user?.username || 'You'} compact />
            </span>
            <div>
              <CustomTagPill label={previewLabel} gradient={previewGradient} style={previewStyle} />
            </div>
          </div>
        </div>

        <div className="ts-preview-foot">
          <div className="ts-preview-attempts">
            <span className={`ts-status-pill ts-status-pill--${submission.status}`}>
              {t(STATUS_KEY[submission.status])}
            </span>
            <span>
              {t('shopCustomAttempts')
                .replace('{used}', String(submission.attempts_used))
                .replace('{max}', String(submission.max_attempts))}
            </span>
          </div>
          <button
            type="button"
            className="ts-btn ts-btn--primary ts-btn--lg ts-btn--full"
            disabled={busy || reservedRole || label.trim().length < 2}
            onClick={() => void submit()}
          >
            {busy
              ? t('shopCustomSubmitting')
              : submission.status === 'rejected'
                ? t('shopCustomResubmit')
                : t('shopCustomSubmit')}
          </button>
        </div>
      </div>
    </div>
  );
});

export const CustomTagPanel = memo(function CustomTagPanel({
  config,
  methods,
  onBuySlot,
  onSubmitted,
}: {
  config: ShopCustomTagConfig;
  methods: ReadonlyArray<PayMethod>;
  onBuySlot: () => void;
  onSubmitted: () => void;
}) {
  const t = useT();
  const priceLabel = formatCatalogPrice(config, methods);

  return (
    <section className="ts-block" data-ui="tag-shop-custom">
      <div className="ts-block__head">
        <div className="ts-block__left">
          <h2 className="ts-block__title">
            <CrownIcon size={15} />
            <span>{t('shopCustomTitle')}</span>
          </h2>
          {(config.star_bonus_days ?? 0) > 0 && (
            <span className="ts-star-bonus">
              {t('shopStarBonus').replace('{days}', String(config.star_bonus_days))}
            </span>
          )}
        </div>
        {config.enabled && (
          <button type="button" className="ts-btn ts-btn--ghost" onClick={onBuySlot}>
            <PlusIcon size={12} />
            <span>{t('shopCustomBuySlot').replace('{price}', priceLabel)}</span>
          </button>
        )}
      </div>

      {config.submissions.length > 0 && (
        <div className="ts-studio-list">
          {config.submissions.map((sub) => {
            const canEdit =
              sub.status === 'draft' ||
              (sub.status === 'rejected' && sub.attempts_used < sub.max_attempts);
            if (canEdit) {
              return <SubmissionStudio key={sub.id} submission={sub} onSubmitted={onSubmitted} />;
            }
            return (
              <div key={sub.id} className="ts-sub-strip">
                <div className="ts-sub-strip__left">
                  {sub.label && (
                    <CustomTagPill label={sub.label} gradient={sub.gradient} style={sub.style} />
                  )}
                  <span className={`ts-status-pill ts-status-pill--${sub.status}`}>
                    {t(STATUS_KEY[sub.status])}
                  </span>
                  {sub.reject_reason && (
                    <span className="ts-meta-line">
                      {t('shopCustomRejectReason').replace('{reason}', sub.reject_reason)}
                    </span>
                  )}
                </div>
                <span className="ts-meta-line">
                  {t('shopCustomAttempts')
                    .replace('{used}', String(sub.attempts_used))
                    .replace('{max}', String(sub.max_attempts))}
                </span>
              </div>
            );
          })}
        </div>
      )}
    </section>
  );
});
