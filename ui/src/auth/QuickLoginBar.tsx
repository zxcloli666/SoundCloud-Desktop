import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { PROVIDER_LABEL, ProviderGlyph, type ProviderId } from './ProviderGlyphs';
import './QuickLoginBar.css';

const DEFAULT_PROVIDERS: ProviderId[] = ['discord', 'telegram', 'google', 'apple'];

export const QuickLoginBar = memo(function QuickLoginBar({
  fallback = false,
}: {
  fallback?: boolean;
}) {
  const t = useT();
  const loaded = useSlice('login.providers', (p) => p?.loaded ?? false);
  const enabled = useSlice('login.providers', (p) => p?.providers ?? null);

  useEffect(() => {
    if (!loaded) {
      void rpc('login.providers_refresh').catch(() => {});
    }
  }, [loaded]);

  const list = loaded && enabled && enabled.length > 0 ? enabled : DEFAULT_PROVIDERS;
  if (loaded && enabled && enabled.length === 0) return null;

  const start = (provider: string) => {
    void rpc('login.start_provider', { provider, mode: 'login' }).catch(() => {});
  };

  return (
    <div className={fallback ? 'au-quick au-quick--fallback' : 'au-quick'} data-ui="quick-login">
      {fallback && <p className="au-quick__fallback-title">{t('auScBlockedHint')}</p>}
      <div className="au-quick__row">
        {list.map((provider) => {
          const label = PROVIDER_LABEL[provider as ProviderId] ?? provider;
          return (
            <button
              key={provider}
              type="button"
              data-provider={provider}
              title={label}
              aria-label={label}
              onClick={() => start(provider)}
              className="au-quick__btn"
            >
              <ProviderGlyph provider={provider} size={19} />
            </button>
          );
        })}
      </div>
      <p className="au-quick__hint">{t('auQuickHint')}</p>
    </div>
  );
});
