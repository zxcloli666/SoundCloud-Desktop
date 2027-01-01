import { memo, useEffect } from 'react';
import { rpc, useCapabilities } from '../core';
import { StyledNick } from '../nick/StyledNick';
import { Link } from '../router';
import { openStar } from '../star';
import { Avatar, SettingsIcon, ShuffleIcon, StarIcon } from '../ui';
import { useSoundPrintMastheadModel } from './useSoundPrintMasthead';

export const MobileSoundPrintMasthead = memo(function MobileSoundPrintMasthead() {
  const caps = useCapabilities();
  const { t, username, avatarSrc, userUrn, summary, busy, playSound } =
    useSoundPrintMastheadModel();

  useEffect(() => {
    if (username && !avatarSrc) {
      void rpc('auth.account_refresh').catch(() => {});
    }
  }, [username, avatarSrc]);

  return (
    <section id="soundprint" className="lib-masthead">
      <div className="lib-mm__top">
        <Avatar src={avatarSrc} alt={username} size={52} />
        <div data-ui="greeting" className="lib-mm__titles">
          <p className="lib-mm__name">
            <StyledNick userId={userUrn} name={username} />
          </p>
          {summary && (
            <span data-ui="library-profile-summary" className="lib-mm__summary">
              {summary}
            </span>
          )}
        </div>
        {caps.payments && (
          <button
            type="button"
            data-ui="library-style"
            className="lib-mm__style"
            aria-label={t('styleProfileButton')}
            title={t('styleProfileButton')}
            onClick={() => openStar({ tab: 'style' })}
          >
            <StarIcon size={17} filled />
          </button>
        )}
      </div>
      <div className="lib-mm__actions">
        <button
          type="button"
          disabled={busy}
          onClick={playSound}
          className="lib-masthead__cta lib-mm__play"
        >
          <ShuffleIcon size={17} />
          <span>{t('libPlayYourSound')}</span>
        </button>
        <Link
          to="/settings"
          data-ui="library-settings"
          className="lib-mm__settings"
          aria-label={t('settings')}
          title={t('settings')}
        >
          <SettingsIcon size={18} />
        </Link>
      </div>
    </section>
  );
});
