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

const MAX_BADGES = 5;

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

    const vibe = draft.vibe.trim();
    if (vibe) {
      out.push(vibe.length > 18 ? `${vibe.slice(0, 17)}...` : vibe);
    }

    if (draft.cluster !== null) {
      out.push(t('waveClusterBadge', { num: draft.cluster + 1 }));
    }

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

    if (draft.energy >= 0.65) out.push(t('waveEnergyHigh'));
    else if (draft.energy <= 0.35) out.push(t('waveEnergyLow'));

    if (draft.mood >= 0.65) out.push(t('waveMoodBright'));
    else if (draft.mood <= 0.35) out.push(t('waveMoodDark'));

    if (draft.focus >= 0.65) out.push(t('waveFocusWide'));
    else if (draft.focus <= 0.35) out.push(t('waveFocusTight'));

    if (draft.source_balance >= 0.65) out.push(t('waveSourceScene'));
    else if (draft.source_balance <= 0.35) out.push(t('waveSourceSound'));

    if (draft.vocals === 'vocal') out.push(t('waveVocalsVocal'));
    else if (draft.vocals === 'instrumental') out.push(t('waveVocalsInstrumental'));

    if (draft.versions === 'no_remixes') out.push(t('waveVersionsNoRemixes'));
    else if (draft.versions === 'originals') out.push(t('waveVersionsOriginals'));

    if (draft.era === 'new') out.push(t('waveEraNew'));
    else if (draft.era === 'fresh') out.push(t('waveEraFresh'));
    else if (draft.era === 'classic') out.push(t('waveEraClassic'));

    if (draft.duration === 'short') out.push(t('waveDurationShort'));
    else if (draft.duration === 'medium') out.push(t('waveDurationMedium'));
    else if (draft.duration === 'long') out.push(t('waveDurationLong'));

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

    const avoidCount = draft.avoid_tracks.length + draft.avoid_artists.length;
    const excludeCount = draft.exclude_genres.length + draft.exclude_languages.length + avoidCount;
    if (excludeCount > 0) {
      out.push(t('waveExcludeCount', { count: excludeCount }));
    }

    if (draft.hide_liked) out.push(t('waveNoLiked'));
    if (!draft.hide_listened) out.push(t('waveAllowListened'));

    if (out.length <= MAX_BADGES) return out;
    return [...out.slice(0, MAX_BADGES), `+${out.length - MAX_BADGES}`];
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
