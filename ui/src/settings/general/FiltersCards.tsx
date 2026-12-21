import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { BlockedArtist } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { navigate } from '../../router';
import { Avatar, CloseIcon, ShieldIcon, VirtualList } from '../../ui';
import { SettingsBlock, SettingsButton, SettingsCard } from '../primitives';

const EMPTY_BLOCKED: BlockedArtist[] = [];
const EMPTY_KEYWORDS: string[] = [];
const SUGGESTIONS = ['nightcore', 'sped up', 'slowed', 'reverb', 'type beat', '8d audio'] as const;

export const BlockedArtistsCard = memo(function BlockedArtistsCard() {
  const t = useT();
  const blocked = useSlice('library.blocked', (list) => list ?? EMPTY_BLOCKED);

  return (
    <SettingsCard
      title={t('stBlocklistTitle')}
      desc={t('stBlocklistDesc')}
      icon={<ShieldIcon size={17} />}
    >
      {blocked.length === 0 ? (
        <SettingsBlock>
          <span className="set-muted">{t('stBlocklistEmpty')}</span>
        </SettingsBlock>
      ) : (
        <div style={{ maxHeight: 280, overflowY: 'auto', padding: '6px 0' }}>
          <VirtualList
            items={blocked}
            rowHeight={48}
            getKey={(item) => `${item.kind}:${item.id}`}
            renderRow={(artist) => (
              <div
                data-ui="settings-row"
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: 10,
                  height: 48,
                  padding: '0 4px',
                }}
              >
                <Avatar src={artist.avatar_url} alt={artist.name} size={30} />
                <button
                  type="button"
                  className="set-btn"
                  data-tone="quiet"
                  style={{ padding: '0 6px' }}
                  onClick={() =>
                    navigate(
                      artist.kind === 'artist'
                        ? `/artist/${encodeURIComponent(artist.id)}`
                        : `/user/${encodeURIComponent(artist.id)}`,
                    )
                  }
                >
                  {artist.name}
                </button>
                <div style={{ marginLeft: 'auto' }}>
                  <SettingsButton
                    tone="erase"
                    label={t('stBlocklistUnblock')}
                    onClick={() =>
                      void rpc('library.unblock', { kind: artist.kind, id: artist.id }).catch(
                        () => {},
                      )
                    }
                  />
                </div>
              </div>
            )}
          />
        </div>
      )}
    </SettingsCard>
  );
});

export const HiddenKeywordsCard = memo(function HiddenKeywordsCard() {
  const t = useT();
  const keywords = useSlice('settings.core', (s) => s?.blocked_keywords ?? EMPTY_KEYWORDS);
  const [draft, setDraft] = useState('');

  const add = (raw: string) => {
    const clean = raw.trim();
    if (!clean) return;
    const exists = keywords.some((k) => k.toLowerCase() === clean.toLowerCase());
    if (exists) {
      setDraft('');
      return;
    }
    void rpc('settings.patch', { blocked_keywords: [...keywords, clean] }).catch(() => {});
    setDraft('');
  };

  const remove = (word: string) => {
    void rpc('settings.patch', {
      blocked_keywords: keywords.filter((k) => k !== word),
    }).catch(() => {});
  };

  return (
    <SettingsCard
      title={t('stKeywordsTitle')}
      desc={t('stKeywordsDesc')}
      icon={<ShieldIcon size={17} />}
    >
      <SettingsBlock>
        <div className="set-inline-row" style={{ marginBottom: 10 }}>
          <input
            type="text"
            value={draft}
            maxLength={60}
            placeholder={t('stKeywordsPlaceholder')}
            className="set-input"
            style={{ flex: 1 }}
            onChange={(e) => setDraft(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter') add(draft);
            }}
          />
          <SettingsButton tone="accent" label={t('stKeywordsAdd')} onClick={() => add(draft)} />
        </div>

        {keywords.length > 0 && (
          <div className="set-inline-row" style={{ marginBottom: 10 }}>
            {keywords.map((word) => (
              <span key={word} className="set-chip">
                <span>{word}</span>
                <button
                  type="button"
                  style={{
                    border: 0,
                    background: 'transparent',
                    color: 'inherit',
                    cursor: 'pointer',
                    padding: 0,
                  }}
                  onClick={() => remove(word)}
                >
                  <CloseIcon size={10} />
                </button>
              </span>
            ))}
          </div>
        )}

        <div className="set-inline-row">
          {SUGGESTIONS.filter(
            (s) => !keywords.some((k) => k.toLowerCase() === s.toLowerCase()),
          ).map((sug) => (
            <button key={sug} type="button" className="sound-mini-btn" onClick={() => add(sug)}>
              + {sug}
            </button>
          ))}
        </div>
      </SettingsBlock>
    </SettingsCard>
  );
});
