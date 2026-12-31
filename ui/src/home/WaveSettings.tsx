import { memo, useCallback, useMemo } from 'react';
import { rpc } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import { AudioLinesIcon, Chip, SlidersIcon } from '../ui';
import {
  isDraftDefault,
  openWaveConstructor,
  resolvePresetTitle,
  useWaveSettingsSlice,
} from './cosmos';
import './WaveSettings.css';

export const WaveSettings = memo(function WaveSettings() {
  const t = useT();
  const { draft, presets } = useWaveSettingsSlice();
  const tuned = !isDraftDefault(draft);
  const presetName = resolvePresetTitle(draft.active_preset, presets, t);

  const openVibe = useCallback(() => {
    void rpc('library.search_prefs', { mode: 'vibe' }).catch(() => {});
    navigate('/search');
  }, []);

  const badges = useMemo(() => {
    const out: string[] = [];
    if (presetName) out.push(presetName);

    const discPct = Math.round(draft.discovery * 100);
    if (Math.abs(draft.discovery - 0.5) >= 0.05) {
      out.push(
        draft.discovery > 0.5
          ? t('waveDiscoveryBadgeOpen', { pct: discPct })
          : t('waveDiscoveryBadgeMine', { pct: 100 - discPct }),
      );
    }

    if (draft.popularity >= 0.6) out.push(t('wavePopHits'));
    else if (draft.popularity <= 0.4) out.push(t('wavePopUnder'));

    if (draft.versions === 'no_remixes') out.push(t('waveVersionsNoRemixes'));
    else if (draft.versions === 'originals') out.push(t('waveVersionsOriginals'));

    const seedCount = draft.seed_tracks.length + draft.seed_artists.length;
    if (draft.anchor === 'recent') out.push(t('waveAnchorRecent'));
    else if (draft.anchor === 'custom' && seedCount > 0) {
      out.push(t('waveSeedsCount', { count: seedCount }));
    }

    if (draft.genres.length > 0) {
      out.push(`${t('homeGenres')} · ${draft.genres.length}`);
    }
    if (draft.languages.length > 0) {
      out.push(`${draft.languages.length} ${t('homeLangShort')}`);
    }
    if (draft.hide_liked) out.push(t('waveNoLiked'));
    if (!draft.hide_listened) out.push(t('waveAllowListened'));

    return out;
  }, [draft, presetName, t]);

  return (
    <div data-ui="wave-settings" role="group" aria-label={t('homeWaveSettings')} className="ws-box">
      <div className="ws-bar">
        <button
          type="button"
          data-ui="wave-constructor-open"
          className={tuned ? 'ws-launch is-tuned' : 'ws-launch'}
          onClick={openWaveConstructor}
        >
          <span className="ws-round" aria-hidden="true">
            <SlidersIcon size={13} />
          </span>
          <span className="ws-title">{presetName ?? t('waveTuneBtn')}</span>
          {tuned && <span className="ws-dot" aria-hidden="true" />}
        </button>
        <Chip
          dataUi="vibe-search"
          icon={<AudioLinesIcon size={12} />}
          label={t('homeVibe')}
          title={t('homeVibeHint')}
          onClick={openVibe}
        />
      </div>

      {badges.length > 0 && (
        <div className="ws-badges">
          {badges.map((label) => (
            <button key={label} type="button" className="ws-badge" onClick={openWaveConstructor}>
              {label}
            </button>
          ))}
        </div>
      )}
    </div>
  );
});
