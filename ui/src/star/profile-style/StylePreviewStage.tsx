import { type CSSProperties, memo, useMemo } from 'react';
import type { NickStyleView, PayAura, PayAuraId, UnlockedTagView } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { useNickCss } from '../../nick/useNickStyle';
import { CustomTagPill, UserTagBadge } from '../../tags/UserTagBadge';
import { Avatar, LockIcon, SparklesIcon } from '../../ui';
import { openStar } from '../openStar';

function auraRingStyle(aura: PayAura | null): CSSProperties | undefined {
  if (!aura || aura.orbs.length < 3) return undefined;
  const [a, b, c] = aura.orbs;
  return {
    background: `conic-gradient(from 0deg, ${a}, ${b}, ${c}, ${a})`,
    boxShadow: `0 0 18px ${a}44`,
  };
}

function auraFallbackTextStyle(aura: PayAura | null): CSSProperties | undefined {
  if (!aura?.name_gradient) return undefined;
  return {
    backgroundImage: aura.name_gradient,
    WebkitBackgroundClip: 'text',
    backgroundClip: 'text',
    WebkitTextFillColor: 'transparent',
  };
}

function stageAmbientStyle(aura: PayAura | null): CSSProperties | undefined {
  if (!aura || aura.orbs.length < 2) return undefined;
  return {
    '--ps-orb-a': aura.orbs[0],
    '--ps-orb-b': aura.orbs[1],
  } as CSSProperties;
}

export const StylePreviewStage = memo(function StylePreviewStage({
  userUrn,
  username,
  avatarUrl,
  hasStar,
  aura,
  presets,
  customHex,
  nickDraft,
  activeTag,
  onPickAura,
  onPickCustomAura,
}: {
  userUrn: string | null;
  username: string;
  avatarUrl: string | null;
  hasStar: boolean;
  aura: PayAura | null;
  presets: ReadonlyArray<PayAura>;
  customHex: string;
  nickDraft: NickStyleView | null;
  activeTag: UnlockedTagView | null | undefined;
  onPickAura: (id: PayAuraId) => void;
  onPickCustomAura: (hex: string) => void;
}) {
  const t = useT();
  const profileNickCss = useNickCss(nickDraft);
  const chatNickCss = useNickCss(nickDraft, { compact: true });
  const fallbackNickCss = useMemo(
    () => (hasStar ? auraFallbackTextStyle(aura) : undefined),
    [hasStar, aura],
  );
  const profileTitleStyle = profileNickCss ?? fallbackNickCss;
  const chatTitleStyle = chatNickCss;
  const ringStyle = hasStar ? auraRingStyle(aura) : undefined;
  const activeAuraId = aura?.id ?? 'aurora';

  const renderTag = (compact: boolean) => {
    if (activeTag !== undefined) {
      if (!activeTag) return null;
      return (
        <CustomTagPill
          label={activeTag.label}
          gradient={activeTag.gradient}
          style={activeTag.style}
          compact={compact}
        />
      );
    }
    return userUrn ? <UserTagBadge userId={userUrn} compact={compact} /> : null;
  };

  return (
    <section
      className="ps-stage"
      data-ui="profile-style-stage"
      style={hasStar ? stageAmbientStyle(aura) : undefined}
    >
      <div className="ps-stage__cards">
        <div className="ps-preview-card">
          <span className="ps-preview-card__eyebrow">{t('stylePreviewProfile')}</span>
          <div className="ps-preview-profile">
            <div className={ringStyle ? 'ps-av-ring has-aura' : 'ps-av-ring'}>
              {ringStyle && <span className="ps-av-ring__glow" style={ringStyle} />}
              <span className="ps-av-ring__inner">
                <Avatar src={avatarUrl} alt={username} size={50} />
              </span>
            </div>
            <div className="ps-preview-profile__copy">
              <div className="ps-preview-profile__badges">{renderTag(false)}</div>
              <div className="ps-preview-profile__name" style={profileTitleStyle}>
                {username}
              </div>
            </div>
          </div>
        </div>

        <div className="ps-preview-card">
          <span className="ps-preview-card__eyebrow">{t('stylePreviewChat')}</span>
          <div className="ps-preview-chat">
            <Avatar src={avatarUrl} alt={username} size={32} />
            <div className="ps-preview-chat__bub">
              <div className="ps-preview-chat__head">
                <span className="ps-preview-chat__name" style={chatTitleStyle}>
                  {username}
                </span>
                {renderTag(true)}
                <span className="ps-preview-chat__time">19:42</span>
              </div>
              <p className="ps-preview-chat__msg">{t('stylePreviewMessage')}</p>
            </div>
          </div>
        </div>
      </div>

      <div className="ps-aura-bar" data-ui="profile-style-aura">
        <span className="ps-aura-bar__label">
          <SparklesIcon size={12} />
          <span>{t('styleAuraTitle')}</span>
        </span>
        {hasStar ? (
          <div className="ps-aura-bar__swatches">
            {presets.map((preset) => {
              const active = preset.id === activeAuraId;
              const o0 = preset.orbs[0] ?? '#a855f7';
              const o1 = preset.orbs[1] ?? o0;
              const o2 = preset.orbs[2] ?? o1;
              return (
                <button
                  key={preset.id}
                  type="button"
                  title={preset.name || preset.id}
                  aria-label={preset.name || preset.id}
                  aria-pressed={active}
                  className={active ? 'ps-aura-dot is-active' : 'ps-aura-dot'}
                  onClick={() => onPickAura(preset.id)}
                  style={{
                    background: `conic-gradient(from 0deg, ${o0}, ${o1}, ${o2}, ${o0})`,
                    boxShadow: active
                      ? `0 0 0 2px rgb(var(--ink) / 0.92), 0 0 12px ${o0}80`
                      : undefined,
                  }}
                />
              );
            })}
            <label
              className={activeAuraId === 'custom' ? 'ps-aura-custom is-active' : 'ps-aura-custom'}
              title={t('usrAuraCustom')}
              style={
                activeAuraId === 'custom'
                  ? { boxShadow: `0 0 0 2px rgb(var(--ink) / 0.92), 0 0 12px ${customHex}80` }
                  : undefined
              }
            >
              <input
                type="color"
                value={customHex}
                onChange={(e) => onPickCustomAura(e.target.value)}
                className="ps-aura-custom__input"
              />
              <SparklesIcon size={11} />
            </label>
          </div>
        ) : (
          <div className="ps-aura-bar__lock">
            <span className="ps-aura-bar__lock-text">
              <LockIcon size={12} />
              <span>{t('styleAuraLocked')}</span>
            </span>
            <button
              type="button"
              className="ts-btn ts-btn--ghost"
              onClick={() => openStar({ intent: 'buy' })}
            >
              {t('nickOpenStar')}
            </button>
          </div>
        )}
      </div>
    </section>
  );
});
