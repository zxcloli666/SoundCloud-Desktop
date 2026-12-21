import { type CSSProperties, memo, useState } from 'react';
import { rpc } from '../../core';
import type { RecapData } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import { navigate } from '../../router';
import {
  Avatar,
  Button,
  ClockIcon,
  formatCount,
  imageProxyUrl,
  MoonIcon,
  RefreshIcon,
  SparklesIcon,
  SunIcon,
  UserIcon,
} from '../../ui';
import { RecapTrackChip } from '../RecapTrackChip';
import {
  archetypeMeta,
  badgeLabelKey,
  buildTwinClues,
  traitLabelKey,
  twinSubtitleKey,
} from '../types';
import type { PreviewTarget } from '../useRecapAudio';

export const ActNightVsDay = memo(function ActNightVsDay({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const contrast = data.insights.contrast_3am_vs_day;
  if (!contrast) return null;

  return (
    <div className="rc-act rc-act--contrast">
      <div className="rc-eyebrow">{t('recapRhythmEyebrow')}</div>
      <div className="rc-contrast rc-contrast--hero">
        {contrast.night_track && (
          <div className="rc-contrast__side rc-contrast__side--night">
            <div className="rc-contrast__head">
              <MoonIcon size={16} />
              <span>{t('recapNightLabel', { pct: contrast.night_share_pct })}</span>
            </div>
            {contrast.night_genre && (
              <div className="rc-contrast__genre">{contrast.night_genre}</div>
            )}
            <RecapTrackChip
              urn={contrast.night_track.urn}
              title={contrast.night_track.title}
              artistName={contrast.night_track.artist_name}
              artworkUrl={contrast.night_track.artwork_url}
              durationMs={contrast.night_track.duration_ms}
              highlight={contrast.night_track.highlight}
              onPreview={onPreview}
            />
          </div>
        )}
        {contrast.day_track && (
          <div className="rc-contrast__side rc-contrast__side--day">
            <div className="rc-contrast__head">
              <SunIcon size={16} />
              <span>{t('recapDayLabel', { pct: contrast.day_share_pct })}</span>
            </div>
            {contrast.day_genre && <div className="rc-contrast__genre">{contrast.day_genre}</div>}
            <RecapTrackChip
              urn={contrast.day_track.urn}
              title={contrast.day_track.title}
              artistName={contrast.day_track.artist_name}
              artworkUrl={contrast.day_track.artwork_url}
              durationMs={contrast.day_track.duration_ms}
              highlight={contrast.day_track.highlight}
              onPreview={onPreview}
            />
          </div>
        )}
      </div>
    </div>
  );
});

export const ActTasteCoords = memo(function ActTasteCoords({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const { time_machine: timeMachine, underground } = data.insights;
  const gem = underground?.rarest_gem ?? null;

  return (
    <div className="rc-act rc-act--coords">
      <div className="rc-eyebrow">{t('recapCoordsEyebrow')}</div>
      <div className="rc-duo-grid">
        {timeMachine && (
          <div className="rc-glass-card rc-glass-card--spacious">
            <div className="rc-glass-card__head">
              <ClockIcon size={16} />
              <span>{t('recapMedianYear', { year: timeMachine.median_release_year })}</span>
            </div>
            <div className="rc-big-stat">
              {t('recapMusicAge', { years: timeMachine.music_age_years })}
            </div>
            {timeMachine.oldest_track && (
              <RecapTrackChip
                urn={timeMachine.oldest_track.track.urn}
                title={timeMachine.oldest_track.track.title}
                artistName={timeMachine.oldest_track.track.artist_name}
                artworkUrl={timeMachine.oldest_track.track.artwork_url}
                durationMs={timeMachine.oldest_track.track.duration_ms}
                highlight={timeMachine.oldest_track.track.highlight}
                meta={t('recapOldestTrack', { year: timeMachine.oldest_track.release_year })}
                onPreview={onPreview}
                compact
              />
            )}
          </div>
        )}
        {underground && (
          <div className="rc-glass-card rc-glass-card--spacious">
            <div className="rc-glass-card__head">
              <SparklesIcon size={16} />
              <span>{t('recapRareGem')}</span>
            </div>
            <div className="rc-big-stat">
              {t('recapUndergroundScore', { pct: underground.underground_score_pct })}
            </div>
            {gem && (
              <>
                <p className="rc-glass-card__sub">
                  {t('recapRareGemSub', {
                    plays: gem.plays,
                    scPlays: formatCount(gem.sc_play_count),
                  })}
                </p>
                <RecapTrackChip
                  urn={gem.track.urn}
                  title={gem.track.title}
                  artistName={gem.track.artist_name}
                  artworkUrl={gem.track.artwork_url}
                  durationMs={gem.track.duration_ms}
                  highlight={gem.track.highlight}
                  onPreview={onPreview}
                  compact
                />
              </>
            )}
          </div>
        )}
      </div>
    </div>
  );
});

export const ActSoundTwin = memo(function ActSoundTwin({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const [saving, setSaving] = useState(false);
  const twin = data.sound_twin;
  if (!twin) return null;

  const isRevealed = twin.is_revealed && Boolean(twin.name);
  const isClub = twin.kind === 'club';
  const selfVisible = data.twin_visible;

  const displayName = isClub
    ? t('recapTwinClubName')
    : isRevealed
      ? twin.name
      : t('recapTwinAnonName');

  const subtitle = isClub
    ? t('recapTwinSubClub', { count: Math.max(2, twin.cluster_size) })
    : t(twinSubtitleKey(twin.subtitle_key));

  const clues = buildTwinClues(twin, data.year, t, 4);
  const auraStyle = twin.twin_aura_hex
    ? ({ '--rc-twin-aura': twin.twin_aura_hex } as CSSProperties)
    : undefined;

  const toggleVisibility = (e: React.MouseEvent) => {
    e.stopPropagation();
    if (saving) return;
    setSaving(true);
    void rpc('ui.recap_set_twin_visibility', { visible: !selfVisible })
      .catch(() => {})
      .finally(() => setSaving(false));
  };

  return (
    <div className="rc-act rc-act--twin" onPointerDown={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapTwinEyebrow')}</div>
      <div className="rc-twin-hero">
        {isRevealed ? (
          <div
            className={twin.twin_aura_hex ? 'rc-twin-avatar is-aura' : 'rc-twin-avatar'}
            style={auraStyle}
          >
            <Avatar
              src={imageProxyUrl(twin.avatar_url ?? null, 't500x500')}
              alt={displayName}
              size={64}
            />
          </div>
        ) : (
          <div className="rc-twin-orb" style={auraStyle} aria-hidden="true">
            <UserIcon size={32} />
          </div>
        )}
        <div className="rc-twin-hero__copy">
          <div className="rc-pill-row rc-pill-row--left">
            <span className="rc-pill is-accent">
              {t('recapTwinMatch', { pct: twin.similarity_pct })}
            </span>
          </div>
          {isRevealed && twin.urn ? (
            <button
              type="button"
              className="rc-title-btn rc-title-btn--left"
              onClick={(e) => {
                e.stopPropagation();
                navigate(`/user/${encodeURIComponent(twin.urn!)}`);
              }}
            >
              <StyledNick userId={twin.urn} name={displayName} compact />
            </button>
          ) : (
            <div className="rc-twin-anon-title">{displayName}</div>
          )}
          <div className="rc-glass-card__sub">{subtitle}</div>
        </div>
      </div>

      {clues.length > 0 && (
        <div className="rc-pill-row">
          {clues.map((clue) => (
            <span key={clue} className="rc-pill">
              {clue}
            </span>
          ))}
        </div>
      )}

      <div className="rc-twin-cols">
        {twin.shared_tracks.length > 0 && (
          <div className="rc-glass-card">
            <div className="rc-glass-card__head">{t('recapTwinShared')}</div>
            <div className="rc-stack-sm">
              {twin.shared_tracks.slice(0, 2).map((tr) => (
                <RecapTrackChip
                  key={tr.urn}
                  urn={tr.urn}
                  title={tr.title}
                  artistName={tr.artist_name}
                  artworkUrl={tr.artwork_url}
                  durationMs={tr.duration_ms}
                  highlight={tr.highlight}
                  meta={tr.plays ? t('recapTwinTrackPlays', { count: tr.plays }) : undefined}
                  onPreview={onPreview}
                  compact
                />
              ))}
            </div>
          </div>
        )}
        {twin.gift_tracks.length > 0 && (
          <div className="rc-glass-card">
            <div className="rc-glass-card__head">{t('recapTwinGifts')}</div>
            <div className="rc-stack-sm">
              {twin.gift_tracks.slice(0, 2).map((tr) => (
                <RecapTrackChip
                  key={tr.urn}
                  urn={tr.urn}
                  title={tr.title}
                  artistName={tr.artist_name}
                  artworkUrl={tr.artwork_url}
                  durationMs={tr.duration_ms}
                  highlight={tr.highlight}
                  meta={tr.plays ? t('recapTwinTrackPlays', { count: tr.plays }) : undefined}
                  onPreview={onPreview}
                  compact
                />
              ))}
            </div>
          </div>
        )}
      </div>

      <div className="rc-twin-optin">
        <button
          type="button"
          data-ui="recap-twin-toggle"
          className={selfVisible ? 'rc-twin-toggle is-on' : 'rc-twin-toggle'}
          disabled={saving}
          aria-pressed={selfVisible}
          onClick={toggleVisibility}
        >
          <span className="rc-twin-toggle__dot" />
          <span>{selfVisible ? t('recapTwinToggleOn') : t('recapTwinToggleOff')}</span>
        </button>
        <div className="rc-twin-optin__hint">{t('recapTwinToggleHint')}</div>
      </div>
    </div>
  );
});

export const ActArchetypeFinale = memo(function ActArchetypeFinale({
  data,
  onRestart,
}: {
  data: RecapData;
  onRestart: () => void;
}) {
  const t = useT();
  const meta = archetypeMeta(data.archetype.id);

  const openStudio = (e: React.MouseEvent) => {
    e.stopPropagation();
    void rpc('ui.recap_set_mode', { mode: 'studio' }).catch(() => {});
  };
  const openExplorer = (e: React.MouseEvent) => {
    e.stopPropagation();
    void rpc('ui.recap_set_mode', { mode: 'explorer' }).catch(() => {});
  };

  return (
    <div className="rc-act rc-act--finale" onPointerDown={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapFinaleEyebrow')}</div>
      <div className="rc-dna-chip">{data.archetype.dna_code}</div>
      <h1 className="rc-finale__title">{t(meta.title)}</h1>
      <p className="rc-lead">{t(meta.desc)}</p>

      {data.archetype.traits.length > 0 && (
        <div className="rc-pill-row">
          {data.archetype.traits.slice(0, 4).map((tr) => (
            <span key={tr} className="rc-pill is-accent">
              {t(traitLabelKey(tr))}
            </span>
          ))}
        </div>
      )}

      {data.badges.length > 0 && (
        <div className="rc-badges-strip">
          {data.badges.slice(0, 4).map((b) => (
            <div key={b.id} className={`rc-badge rc-badge--${b.tier}`}>
              <span className="rc-badge__name">{t(badgeLabelKey(b.id))}</span>
              <span className="rc-badge__val">{b.value}</span>
            </div>
          ))}
        </div>
      )}

      <div className="rc-finale__actions">
        <Button variant="primary" size="md" onClick={openStudio}>
          {t('recapFinaleStudio')}
        </Button>
        <Button variant="ghost" size="md" onClick={openExplorer}>
          {t('recapFinaleExplore')}
        </Button>
        <Button
          variant="ghost"
          size="md"
          icon={<RefreshIcon size={14} />}
          onClick={(e) => {
            e.stopPropagation();
            onRestart();
          }}
        >
          {t('recapFinaleReplay')}
        </Button>
      </div>
    </div>
  );
});
