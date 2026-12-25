import { memo, useState } from 'react';
import { PROVIDER_LABEL, ProviderGlyph, type ProviderId } from '../../auth/ProviderGlyphs';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { SettingsBlock, SettingsButton } from '../primitives';

const EXTERNAL_PROVIDERS: ProviderId[] = ['discord', 'telegram', 'google', 'apple'];

export const ProvidersCard = memo(function ProvidersCard() {
  const t = useT();
  const account = useSlice('auth.account', (a) => a);
  const provPhase = useSlice('login.provider', (p) => p?.phase ?? 'idle');
  const provName = useSlice('login.provider', (p) => p?.provider ?? null);
  const [busyProvider, setBusyProvider] = useState<string | null>(null);

  if (!account?.loaded) return null;

  const linkedMap = new Map(account.providers.map((item) => [item.provider, item]));
  const totalMethods = account.providers.length;
  const enabled = new Set(account.enabled_providers);
  const visible = EXTERNAL_PROVIDERS.filter((id) => enabled.has(id) || linkedMap.has(id));
  if (visible.length === 0) return null;

  const unlink = async (provider: string) => {
    setBusyProvider(provider);
    try {
      await rpc('auth.unlink_provider', { provider });
    } catch {
    } finally {
      setBusyProvider(null);
    }
  };

  return (
    <SettingsBlock mark="settings-row">
      <div style={{ marginBottom: 8 }}>
        <div style={{ fontSize: 13, fontWeight: 600 }}>{t('accProvidersTitle')}</div>
        <div className="set-muted">{t('accProvidersDesc')}</div>
      </div>
      <div className="acc-prov-list" data-ui="account-providers">
        {visible.map((id) => {
          const linked = linkedMap.get(id);
          const pending = provName === id && (provPhase === 'starting' || provPhase === 'waiting');
          const busy = busyProvider === id || pending;
          const canUnlink = linked !== undefined && totalMethods > 1;
          const meta = linked
            ? linked.username || linked.display_name || t('accProviderLinked')
            : t('accProviderNotLinked');

          return (
            <div key={id} className="acc-prov-row">
              <div className="acc-prov-left">
                <span className="acc-prov-ic">
                  <ProviderGlyph provider={id} size={15} />
                </span>
                <div style={{ minWidth: 0 }}>
                  <div className="acc-prov-name">{PROVIDER_LABEL[id]}</div>
                  <div className="acc-prov-meta">{meta}</div>
                </div>
              </div>
              {linked ? (
                <SettingsButton
                  disabled={busy || !canUnlink}
                  label={t('accProviderUnlink')}
                  onClick={() => void unlink(id)}
                />
              ) : (
                <SettingsButton
                  tone="accent"
                  disabled={busy}
                  label={pending ? t('auSigningIn') : t('accProviderConnect')}
                  onClick={() =>
                    void rpc('login.start_provider', { provider: id, mode: 'link' }).catch(() => {})
                  }
                />
              )}
            </div>
          );
        })}
      </div>
    </SettingsBlock>
  );
});
