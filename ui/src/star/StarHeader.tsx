import { memo } from 'react';
import { rpc, useMobileUi, useSlice } from '../core';
import { useT } from '../i18n';
import { ChevronLeftIcon, PaletteIcon, SparklesIcon, StarIcon } from '../ui';
import type { StarTab } from './openStar';
import { GiftIcon } from './StarIcons';

export const StarHeader = memo(function StarHeader({
  tab,
  onTabChange,
}: {
  tab: StarTab;
  onTabChange: (tab: StarTab) => void;
}) {
  const t = useT();
  const mobile = useMobileUi();
  const backStep = useSlice('pay.chooser', (c) => c?.back_step ?? null);

  const title =
    tab === 'style'
      ? t('styleTitle')
      : tab === 'tags'
        ? t('shopOpenStore')
        : tab === 'gift'
          ? 'STAR BOX'
          : 'STAR';
  const tabsOnly = mobile && tab === 'style';

  return (
    <header data-ui="star-header" className={tabsOnly ? 'sp-header is-tabs-only' : 'sp-header'}>
      {!tabsOnly && (
        <div className="sp-header__left">
          {tab === 'star' && backStep ? (
            <button
              type="button"
              aria-label={t('spBack')}
              data-ui="back"
              className="sp-back-btn star-in"
              onClick={() => void rpc('pay.back').catch(() => {})}
            >
              <ChevronLeftIcon size={20} />
            </button>
          ) : (
            <span className="sp-header__star">
              {tab === 'style' ? (
                <PaletteIcon size={20} />
              ) : tab === 'tags' ? (
                <SparklesIcon size={20} />
              ) : tab === 'gift' ? (
                <GiftIcon size={20} />
              ) : (
                <StarIcon size={20} filled />
              )}
            </span>
          )}
          <h1 className="sp-header__title">{title}</h1>
        </div>
      )}

      <nav className="sp-header__tabs" aria-label="STAR sections">
        <button
          type="button"
          className={tab === 'star' ? 'sp-header__tab is-active' : 'sp-header__tab'}
          aria-pressed={tab === 'star'}
          onClick={() => onTabChange('star')}
        >
          <StarIcon size={13} filled={tab === 'star'} />
          <span>STAR</span>
        </button>
        <button
          type="button"
          data-ui="star-tab-style"
          className={tab === 'style' ? 'sp-header__tab is-active' : 'sp-header__tab'}
          aria-pressed={tab === 'style'}
          onClick={() => onTabChange('style')}
        >
          <PaletteIcon size={13} />
          <span>{t('styleTab')}</span>
        </button>
        <button
          type="button"
          data-ui="star-tab-tags"
          className={tab === 'tags' ? 'sp-header__tab is-active' : 'sp-header__tab'}
          aria-pressed={tab === 'tags'}
          onClick={() => onTabChange('tags')}
        >
          <SparklesIcon size={13} />
          <span>{t('shopTagsTab')}</span>
        </button>
        <button
          type="button"
          data-ui="star-tab-gift"
          className={tab === 'gift' ? 'sp-header__tab is-active' : 'sp-header__tab'}
          aria-pressed={tab === 'gift'}
          onClick={() => onTabChange('gift')}
        >
          <GiftIcon size={13} />
          <span>STAR BOX</span>
        </button>
      </nav>
    </header>
  );
});
