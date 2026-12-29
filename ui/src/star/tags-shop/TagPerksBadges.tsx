import { memo } from 'react';
import { useT } from '../../i18n';
import { StarIcon } from '../../ui';
import { DiscordMarkIcon } from '../StarIcons';
import './tags-shop-perks.css';

export type DiscordRoleRarity = 'epic' | 'legendary';

export function isDiscordRoleRarity(
  rarity: string | null | undefined,
): rarity is DiscordRoleRarity {
  return rarity === 'epic' || rarity === 'legendary';
}

export function discordRoleName(rarity: DiscordRoleRarity): string {
  return rarity === 'legendary' ? '✦ Legendary' : '◈ Epic';
}

export const StarBonusPill = memo(function StarBonusPill({
  days,
  compact = false,
}: {
  days: number;
  compact?: boolean;
}) {
  const t = useT();
  if (days <= 0) return null;
  return (
    <span className={compact ? 'ts-star-bonus ts-star-bonus--compact' : 'ts-star-bonus'}>
      <StarIcon size={compact ? 8 : 9} filled />
      <span>{t('shopStarBonus').replace('{days}', String(days))}</span>
    </span>
  );
});

export const DiscordRolePill = memo(function DiscordRolePill({
  rarity,
  compact = false,
  showName = false,
}: {
  rarity: DiscordRoleRarity;
  compact?: boolean;
  showName?: boolean;
}) {
  const t = useT();
  const roleLabel = discordRoleName(rarity);
  const label = showName ? roleLabel : compact ? 'Discord' : t('shopDiscordRoleShort');
  return (
    <span
      className={`ts-ds-pill ts-ds-pill--${rarity}${compact ? ' ts-ds-pill--compact' : ''}`}
      title={`${t('shopDiscordRoleShort')}: ${roleLabel}`}
    >
      <DiscordMarkIcon size={compact ? 9 : 10} />
      <span className="ts-ds-pill__text">{label}</span>
    </span>
  );
});

export const CheckoutPerksList = memo(function CheckoutPerksList({
  starDays,
  discordKind,
  rarity,
  tagLabel,
}: {
  starDays: number;
  discordKind: 'none' | 'catalog' | 'custom' | 'case';
  rarity?: DiscordRoleRarity;
  tagLabel?: string;
}) {
  const t = useT();
  const hasStar = starDays > 0;
  const discordText =
    discordKind === 'catalog' && rarity && tagLabel
      ? t('shopCheckoutDiscordCatalog')
          .replace('{role}', discordRoleName(rarity))
          .replace('{label}', tagLabel)
      : discordKind === 'custom'
        ? t('shopCheckoutDiscordCustom')
        : discordKind === 'case'
          ? t('shopCheckoutDiscordCase')
          : null;

  if (!hasStar && !discordText) return null;

  const discordTone =
    discordKind === 'custom' ? 'legendary' : rarity === 'legendary' ? 'legendary' : 'epic';

  return (
    <div className="ts-co-perks" data-ui="tag-shop-checkout-perks">
      <div className="ts-co-perks__head">{t('shopCheckoutIncludes')}</div>
      <div className="ts-co-perks__list">
        {hasStar && (
          <div className="ts-co-perk ts-co-perk--star">
            <span className="ts-co-perk__ico">
              <StarIcon size={12} filled />
            </span>
            <span>{t('shopCheckoutStarInstant').replace('{days}', String(starDays))}</span>
          </div>
        )}
        {discordText && (
          <div className={`ts-co-perk ts-co-perk--${discordTone}`}>
            <span className="ts-co-perk__ico">
              <DiscordMarkIcon size={12} />
            </span>
            <span>{discordText}</span>
          </div>
        )}
      </div>
    </div>
  );
});
