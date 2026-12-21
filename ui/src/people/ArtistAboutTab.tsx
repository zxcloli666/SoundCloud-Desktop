import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import { CheckIcon, GlobeIcon, MicVocalIcon, RichText, SocialIcon } from '../ui';
import './ArtistAboutTab.css';

export const ArtistAboutTab = memo(function ArtistAboutTab() {
  const t = useT();
  const hero = useSlice('ui.artist_hero', (h) => h);
  if (!hero?.loaded) return null;

  return (
    <div className="art-about-grid">
      <div className="art-about-card">
        <h3>
          <MicVocalIcon size={12} />
          <span>{t('artAbout')}</span>
        </h3>
        {hero.bio ? (
          <p className="art-about-bio">
            <RichText parts={hero.bio_parts} fallback={hero.bio} />
          </p>
        ) : (
          <p className="art-about-bio">{t('artNoBio')}</p>
        )}
        <div className="art-about-meta">
          {hero.country && (
            <span className="ui-hero__chip">
              <GlobeIcon size={11} />
              <span>
                {t('artCountry')}: {hero.country}
              </span>
            </span>
          )}
          <span className="ui-hero__chip ui-hero__chip--ok">
            <CheckIcon size={11} />
            <span>
              {t('artConfidence')}: {Math.round(hero.confidence * 100)}%
            </span>
          </span>
        </div>
      </div>

      <div className="art-about-side">
        {hero.sc_accounts.length > 0 && (
          <div className="art-about-card">
            <h3>
              <SocialIcon kind="soundcloud" size={12} />
              <span>{t('artScAccounts')}</span>
            </h3>
            <div className="art-about-list">
              {hero.sc_accounts.map((acc) => {
                const label =
                  acc.role === 'main'
                    ? t('artMainAccount')
                    : acc.role === 'demo'
                      ? t('artDemoAccount')
                      : acc.role;
                return (
                  <button
                    key={acc.sc_user_id}
                    type="button"
                    onClick={() => navigate(`/user/${encodeURIComponent(acc.urn)}`)}
                    className="art-about-row"
                  >
                    <SocialIcon kind="soundcloud" size={14} />
                    <span>{label}</span>
                    <span className="art-about-row__sub">ID {acc.sc_user_id}</span>
                    {acc.verified && (
                      <span className="pp-chip-link__ok">
                        <CheckIcon size={12} />
                      </span>
                    )}
                  </button>
                );
              })}
            </div>
          </div>
        )}

        {hero.socials.length > 0 && (
          <div className="art-about-card">
            <h3>{t('artLinks')}</h3>
            <div className="art-about-list">
              {hero.socials.map((s) => (
                <button
                  key={s.url}
                  type="button"
                  onClick={() => void rpc('opener.open_url', { url: s.url }).catch(() => {})}
                  className="art-about-row"
                >
                  <SocialIcon kind={s.kind} size={14} />
                  <span>{s.label}</span>
                  <span className="art-about-row__sub">{s.source}</span>
                </button>
              ))}
            </div>
          </div>
        )}
      </div>
    </div>
  );
});
