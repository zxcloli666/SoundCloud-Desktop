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
  const contrast = data.insights.contrast3amVsDay;
  if (!contrast) return null;

  return (
    <div className="rc-act rc-act--contrast">
      <div className="rc-eyebrow">{t('recapRhythmEyebrow')}</div>
      <div className="rc-contrast rc-contrast--hero">
        {contrast.nightTrack && (
          <div className="rc-contrast__side rc-contrast__side--night">
            <div className="rc-contrast__head">
              <MoonIcon size={16} />
              <span>{t('recapNightLabel', { pct: contrast.nightSharePct })}</span>
            </div>
            {contrast.nightGenre && <div className="rc-contrast__genre">{contrast.nightGenre}</div>}
            <RecapTrackChip
              urn={contrast.nightTrack.urn}
              title={contrast.nightTrack.title}
              artistName={contrast.nightTrack.artistName}
              artworkUrl={contrast.nightTrack.artworkUrl}
              durationMs={contrast.nightTrack.durationMs}
              highlight={contrast.nightTrack.highlight}
              onPreview={onPreview}
            />
          </div>
        )}
        {contrast.dayTrack && (
          <div className="rc-contrast__side rc-contrast__side--day">
            <div className="rc-contrast__head">
              <SunIcon size={16} />
              <span>{t('recapDayLabel', { pct: contrast.daySharePct })}</span>
            </div>
            {contrast.dayGenre && <div className="rc-contrast__genre">{contrast.dayGenre}</div>}
            <RecapTrackChip
              urn={contrast.dayTrack.urn}
              title={contrast.dayTrack.title}
              artistName={contrast.dayTrack.artistName}
              artworkUrl={contrast.dayTrack.artworkUrl}
              durationMs={contrast.dayTrack.durationMs}
              highlight={contrast.dayTrack.highlight}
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
  const { timeMachine, underground } = data.insights;
  const gem = underground?.rarestGem ?? null;

  return (
    <div className="rc-act rc-act--coords">
      <div className="rc-eyebrow">{t('recapCoordsEyebrow')}</div>
      <div className="rc-duo-grid">
        {timeMachine && (
          <div className="rc-glass-card rc-glass-card--spacious">
            <div className="rc-glass-card__head">
              <ClockIcon size={16} />
              <span>{t('recapMedianYear', { year: timeMachine.medianReleaseYear })}</span>
            </div>
            <div className="rc-big-stat">
              {t('recapMusicAge', { years: timeMachine.musicAgeYears })}
            </div>
            {timeMachine.oldestTrack && (
              <RecapTrackChip
                urn={timeMachine.oldestTrack.track.urn}
                title={timeMachine.oldestTrack.track.title}
                artistName={timeMachine.oldestTrack.track.artistName}
                artworkUrl={timeMachine.oldestTrack.track.artworkUrl}
                durationMs={timeMachine.oldestTrack.track.durationMs}
                highlight={timeMachine.oldestTrack.track.highlight}
                meta={t('recapOldestTrack', { year: timeMachine.oldestTrack.releaseYear })}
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
              {t('recapUndergroundScore', { pct: underground.undergroundScorePct })}
            </div>
            {gem && (
              <>
                <p className="rc-glass-card__sub">
                  {t('recapRareGemSub', {
                    plays: gem.plays,
                    scPlays: formatCount(gem.scPlayCount),
                  })}
                </p>
                <RecapTrackChip
                  urn={gem.track.urn}
                  title={gem.track.title}
                  artistName={gem.track.artistName}
                  artworkUrl={gem.track.artworkUrl}
                  durationMs={gem.track.durationMs}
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
  const twin = data.soundTwin;
  if (!twin) return null;

  const isRevealed = twin.isRevealed && Boolean(twin.name);
  const isClub = twin.kind === 'club';
  const selfVisible = data.twinVisible;

  const displayName = isClub
    ? t('recapTwinClubName')
    : isRevealed
      ? twin.name
      : t('recapTwinAnonName');

  const subtitle = isClub
    ? t('recapTwinSubClub', { count: Math.max(2, twin.clusterSize) })
    : t(twinSubtitleKey(twin.subtitleKey));

  const clues = buildTwinClues(twin, data.year, t, 4);
  const auraStyle = twin.twinAuraHex
    ? ({ '--rc-twin-aura': twin.twinAuraHex } as CSSProperties)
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
            className={twin.twinAuraHex ? 'rc-twin-avatar is-aura' : 'rc-twin-avatar'}
            style={auraStyle}
          >
            <Avatar
              src={imageProxyUrl(twin.avatarUrl ?? null, 't500x500')}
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
              {t('recapTwinMatch', { pct: twin.similarityPct })}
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
        {twin.sharedTracks.length > 0 && (
          <div className="rc-glass-card">
            <div className="rc-glass-card__head">{t('recapTwinShared')}</div>
            <div className="rc-stack-sm">
              {twin.sharedTracks.slice(0, 2).map((tr) => (
                <RecapTrackChip
                  key={tr.urn}
                  urn={tr.urn}
                  title={tr.title}
                  artistName={tr.artistName}
                  artworkUrl={tr.artworkUrl}
                  durationMs={tr.durationMs}
                  highlight={tr.highlight}
                  meta={tr.plays ? t('recapTwinTrackPlays', { count: tr.plays }) : undefined}
                  onPreview={onPreview}
                  compact
                />
              ))}
            </div>
          </div>
        )}
        {twin.giftTracks.length > 0 && (
          <div className="rc-glass-card">
            <div className="rc-glass-card__head">{t('recapTwinGifts')}</div>
            <div className="rc-stack-sm">
              {twin.giftTracks.slice(0, 2).map((tr) => (
                <RecapTrackChip
                  key={tr.urn}
                  urn={tr.urn}
                  title={tr.title}
                  artistName={tr.artistName}
                  artworkUrl={tr.artworkUrl}
                  durationMs={tr.durationMs}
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
      <div className="rc-dna-chip">{data.archetype.dnaCode}</div>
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
