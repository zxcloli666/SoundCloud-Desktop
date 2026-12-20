import { memo, useCallback, useState } from 'react';
import { rpc } from '../../core';
import type {
  CustomTagStatus,
  PayMethod,
  ShopCustomTagConfig,
  ShopCustomTagSubmission,
} from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import {
  TAG_GRADIENT_PRESET_IDS,
  TAG_GRADIENT_PRESETS,
  TAG_SPECIAL_STYLE_IDS,
} from '../../tags/tagStyles';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { CrownIcon } from '../../ui';
import { formatCatalogPrice } from './format';

type LookMode = 'preset' | 'custom' | 'special';

const STATUS_KEY: Record<CustomTagStatus, MessageKey> = {
  draft: 'shopCustomStatusDraft',
  pending_review: 'shopCustomStatusPending',
  approved: 'shopCustomStatusApproved',
  rejected: 'shopCustomStatusRejected',
  exhausted: 'shopCustomStatusExhausted',
};

const SubmissionEditor = memo(function SubmissionEditor({
  submission,
  onSubmitted,
}: {
  submission: ShopCustomTagSubmission;
  onSubmitted: () => void;
}) {
  const t = useT();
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

  const submit = useCallback(async () => {
    const trimmed = label.trim();
    if (!trimmed || busy) return;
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
    <div className="ts-custom-editor">
      <div className="ts-custom-preview-bar">
        <span className="ts-field-label">{t('shopCustomPreview')}</span>
        <CustomTagPill
          label={label.trim() || 'Night Owl'}
          gradient={previewGradient}
          style={previewStyle}
        />
      </div>

      <label className="ts-input-group">
        <span className="ts-field-label">{t('shopCustomLabel')}</span>
        <input
          type="text"
          className="ts-input"
          maxLength={24}
          value={label}
          placeholder={t('shopCustomLabelPh')}
          onChange={(e) => setLabel(e.target.value)}
        />
      </label>

      <div className="ts-mode-tabs">
        {(['preset', 'custom', 'special'] as const).map((next) => (
          <button
            key={next}
            type="button"
            className={mode === next ? 'ts-chip-btn is-active' : 'ts-chip-btn'}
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

      {mode === 'preset' && (
        <div className="ts-swatch-grid">
          {TAG_GRADIENT_PRESET_IDS.map((id) => {
            const [c1, c2] = TAG_GRADIENT_PRESETS[id] ?? ['#38bdf8', '#a855f7'];
            return (
              <button
                key={id}
                type="button"
                className={preset === id ? 'ts-swatch is-active' : 'ts-swatch'}
                style={{ background: `linear-gradient(120deg, ${c1}, ${c2})` }}
                onClick={() => setPreset(id)}
              >
                {id}
              </button>
            );
          })}
        </div>
      )}

      {mode === 'custom' && (
        <div className="ts-color-pair">
          <label className="ts-color-field">
            <input type="color" value={color1} onChange={(e) => setColor1(e.target.value)} />
            <span>{color1}</span>
          </label>
          <label className="ts-color-field">
            <input type="color" value={color2} onChange={(e) => setColor2(e.target.value)} />
            <span>{color2}</span>
          </label>
        </div>
      )}

      {mode === 'special' && (
        <div className="ts-style-grid">
          {TAG_SPECIAL_STYLE_IDS.map((styleId) => (
            <button
              key={styleId}
              type="button"
              className={special === styleId ? 'ts-style-choice is-active' : 'ts-style-choice'}
              onClick={() => setSpecial(styleId)}
            >
              <CustomTagPill label={label.trim() || styleId} style={styleId} compact />
            </button>
          ))}
        </div>
      )}

      {error && <div className="ts-error-box">{error}</div>}

      <button
        type="button"
        className="ts-btn ts-btn--primary"
        disabled={busy || label.trim().length < 2}
        onClick={() => void submit()}
      >
        {busy
          ? t('shopCustomSubmitting')
          : submission.status === 'rejected'
            ? t('shopCustomResubmit')
            : t('shopCustomSubmit')}
      </button>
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
    <section className="ts-section ts-custom-panel" data-ui="tag-shop-custom">
      <div className="ts-section__head">
        <div>
          <h2 className="ts-section__title">
            <CrownIcon size={16} />
            <span>{t('shopCustomTitle')}</span>
          </h2>
          <p className="ts-section__hint">{t('shopCustomSubtitle')}</p>
        </div>
        {config.enabled && (
          <button type="button" className="ts-btn ts-btn--primary" onClick={onBuySlot}>
            {t('shopCustomBuySlot').replace('{price}', priceLabel)}
          </button>
        )}
      </div>

      {config.submissions.length > 0 && (
        <div className="ts-sub-list">
          {config.submissions.map((sub) => {
            const canEdit =
              sub.status === 'draft' ||
              (sub.status === 'rejected' && sub.attempts_used < sub.max_attempts);
            return (
              <div key={sub.id} className="ts-sub-card">
                <div className="ts-sub-card__top">
                  <span className={`ts-status-pill ts-status-pill--${sub.status}`}>
                    {t(STATUS_KEY[sub.status])}
                  </span>
                  <span className="ts-sub-card__attempts">
                    {t('shopCustomAttempts')
                      .replace('{used}', String(sub.attempts_used))
                      .replace('{max}', String(sub.max_attempts))}
                  </span>
                </div>

                {sub.label && !canEdit && (
                  <div className="ts-sub-card__pill">
                    <CustomTagPill label={sub.label} gradient={sub.gradient} style={sub.style} />
                  </div>
                )}

                {sub.reject_reason && (
                  <div className="ts-reject-note">
                    {t('shopCustomRejectReason').replace('{reason}', sub.reject_reason)}
                  </div>
                )}

                {canEdit && <SubmissionEditor submission={sub} onSubmitted={onSubmitted} />}
              </div>
            );
          })}
        </div>
      )}
    </section>
  );
});
