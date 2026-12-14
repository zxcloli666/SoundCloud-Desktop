import { memo } from 'react';
import { rpc } from '../../core';
import type { RecapData } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { navigate } from '../../router';
import {
  Avatar,
  Button,
  CompassIcon,
  formatCount,
  GlobeIcon,
  IdCardIcon,
  imageProxyUrl,
  MoonIcon,
  RotateCcwIcon,
  SunIcon,
} from '../../ui';
import { RecapTrackChip } from '../RecapTrackChip';
import {
  archetypeMeta,
  badgeLabelKey,
  formatDurationMinutes,
  formatIsoDateShort,
  formatMonthLong,
  formatMonthShort,
  formatWeekdayShort,
  moodLabelKey,
  traitLabelKey,
  twinSubtitleKey,
} from '../types';
import type { PreviewTarget } from '../useRecapAudio';

export const ActTwelveEras = memo(function ActTwelveEras({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const lang = useLang();
  const pivot = data.sonic.pivotMonth;

  return (
    <div className="rc-act rc-act--eras" onClick={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapErasEyebrow')}</div>
      {pivot && (
        <div className="rc-pill-row">
          <span className="rc-pill is-accent">
            {t('recapEraPivot', {
              from: formatMonthLong(lang, pivot.fromMonth),
              to: formatMonthLong(lang, pivot.month),
              pct: pivot.shiftPct,
            })}
          </span>
        </div>
      )}
      <div className="rc-eras-grid">
        {data.eras.map((era) => {
          const isPivot = pivot?.month === era.month;
          return (
            <button
              key={era.month}
              type="button"
              className={isPivot ? 'rc-era-tile is-pivot' : 'rc-era-tile'}
              onClick={() => {
                if (!era.topTrack) return;
                onPreview({
                  urn: era.topTrack.urn,
                  startMs: era.topTrack.highlight?.startMs ?? 0,
                  lengthMs: era.topTrack.highlight?.lengthMs ?? 20_000,
                  durationMs: era.topTrack.durationMs,
                });
              }}
            >
              <div className="rc-era-tile__head">
                <span className="rc-era-tile__month">{formatMonthShort(lang, era.month)}</span>
                <span className="rc-era-tile__mood">{t(moodLabelKey(era.moodTag))}</span>
              </div>
              <div className="rc-era-tile__artist">{era.topArtistName || era.topGenre || '-'}</div>
              {era.topTrack && <div className="rc-era-tile__track">{era.topTrack.title}</div>}
              <div className="rc-era-tile__meta">
                {t('recapEraMinutes', { minutes: era.minutes, plays: era.plays })}
              </div>
            </button>
          );
        })}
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
  const twin = data.soundTwin;
  if (!twin) return null;
  const avatar = imageProxyUrl(twin.avatarUrl ?? null, 't300x300');
  const isUser = twin.kind === 'user';

  return (
    <div className="rc-act rc-act--twin" onClick={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapTwinEyebrow')}</div>
      <div className="rc-twin-hero">
        <Avatar src={avatar} alt={twin.name} size={112} />
        <div className="rc-twin-hero__copy">
          <div className="rc-pill is-accent">
            {isUser ? t('recapTwinUserKind') : t('recapTwinArtistKind')} ·{' '}
            {t('recapTwinMatch', { pct: twin.similarityPct })}
          </div>
          <h2
            className="rc-twin-hero__name"
            onClick={() => {
              if (!twin.urn) return;
              navigate(`/user/${encodeURIComponent(twin.urn)}`);
            }}
          >
            {twin.name}
          </h2>
          <p className="rc-twin-hero__sub">{t(twinSubtitleKey(twin.subtitleKey))}</p>
        </div>
      </div>

      {twin.sharedTracks.length > 0 && (
        <div className="rc-twin-section">
          <div className="rc-twin-section__title">{t('recapTwinShared')}</div>
          <div className="rc-twin-list">
            {twin.sharedTracks.slice(0, 2).map((tr) => (
              <RecapTrackChip
                key={tr.urn}
                urn={tr.urn}
                title={tr.title}
                artistName={tr.artistName}
                artworkUrl={tr.artworkUrl}
                durationMs={tr.durationMs}
                highlight={tr.highlight}
                onPreview={onPreview}
                compact
              />
            ))}
          </div>
        </div>
      )}

      {twin.giftTracks.length > 0 && (
        <div className="rc-twin-section">
          <div className="rc-twin-section__title">{t('recapTwinGifts')}</div>
          <div className="rc-twin-list">
            {twin.giftTracks.slice(0, 2).map((tr) => (
              <RecapTrackChip
                key={tr.urn}
                urn={tr.urn}
                title={tr.title}
                artistName={tr.artistName}
                artworkUrl={tr.artworkUrl}
                durationMs={tr.durationMs}
                highlight={tr.highlight}
                onPreview={onPreview}
                compact
              />
            ))}
          </div>
        </div>
      )}
    </div>
  );
});

export const ActRhythmRecords = memo(function ActRhythmRecords({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const lang = useLang();
  const { rhythm, insights } = data;
  const peakHourLabel = `${rhythm.peakHour.toString().padStart(2, '0')}:00`;
  const peakDayLabel = formatWeekdayShort(lang, rhythm.peakWeekday);

  return (
    <div className="rc-act rc-act--rhythm">
      <div className="rc-eyebrow">{t('recapRhythmEyebrow')}</div>
      <div className="rc-pill-row">
        <span className="rc-pill is-accent">
          {t('recapPeakDay')}: {peakDayLabel}
        </span>
        <span className="rc-pill">
          {t('recapPeakHour')}: {peakHourLabel}
        </span>
      </div>
      <div className="rc-cards-2x2">
        {insights.recordDay && (
          <div className="rc-glass-card">
            <div className="rc-glass-card__head">{t('recapRecordDay')}</div>
            <div className="rc-glass-card__val">{insights.recordDay.minutes} min</div>
            <p className="rc-glass-card__sub">
              {t('recapRecordDaySub', {
                date: formatIsoDateShort(lang, insights.recordDay.date),
                minutes: insights.recordDay.minutes,
                plays: insights.recordDay.plays,
              })}
            </p>
          </div>
        )}
        {insights.longestMarathon && (
          <div className="rc-glass-card">
            <div className="rc-glass-card__head">{t('recapMarathon')}</div>
            <div className="rc-glass-card__val">
              {formatDurationMinutes(insights.longestMarathon.durationMinutes)}
            </div>
            <p className="rc-glass-card__sub">
              {t('recapMarathonSub', {
                date: formatIsoDateShort(lang, insights.longestMarathon.date),
                duration: formatDurationMinutes(insights.longestMarathon.durationMinutes),
                tracks: insights.longestMarathon.tracksCount,
              })}
            </p>
          </div>
        )}
        {insights.longestStreak && (
          <div className="rc-glass-card">
            <div className="rc-glass-card__head">{t('recapStreak')}</div>
            <div className="rc-glass-card__val">{insights.longestStreak.days}d</div>
            <p className="rc-glass-card__sub">
              {t('recapStreakSub', {
                days: insights.longestStreak.days,
                start: formatIsoDateShort(lang, insights.longestStreak.startDate),
                end: formatIsoDateShort(lang, insights.longestStreak.endDate),
              })}
            </p>
          </div>
        )}
        {insights.bingeDay && (
          <div className="rc-glass-card">
            <div className="rc-glass-card__head">{t('recapBinge')}</div>
            <p className="rc-glass-card__sub">
              {t('recapBingeSub', {
                plays: insights.bingeDay.playsInDay,
                date: formatIsoDateShort(lang, insights.bingeDay.date),
              })}
            </p>
            <RecapTrackChip
              urn={insights.bingeDay.track.urn}
              title={insights.bingeDay.track.title}
              artistName={insights.bingeDay.track.artistName}
              artworkUrl={insights.bingeDay.track.artworkUrl}
              durationMs={insights.bingeDay.track.durationMs}
              highlight={insights.bingeDay.track.highlight}
              onPreview={onPreview}
              compact
            />
          </div>
        )}
      </div>

      {insights.contrast3amVsDay && (
        <div className="rc-contrast">
          <div className="rc-contrast__side">
            <div className="rc-contrast__label">
              <MoonIcon size={14} />
              <span>{t('recapNightLabel', { pct: insights.contrast3amVsDay.nightSharePct })}</span>
            </div>
            {insights.contrast3amVsDay.nightTrack && (
              <RecapTrackChip
                urn={insights.contrast3amVsDay.nightTrack.urn}
                title={insights.contrast3amVsDay.nightTrack.title}
                artistName={insights.contrast3amVsDay.nightTrack.artistName}
                artworkUrl={insights.contrast3amVsDay.nightTrack.artworkUrl}
                durationMs={insights.contrast3amVsDay.nightTrack.durationMs}
                highlight={insights.contrast3amVsDay.nightTrack.highlight}
                onPreview={onPreview}
                compact
              />
            )}
          </div>
          <div className="rc-contrast__side">
            <div className="rc-contrast__label">
              <SunIcon size={14} />
              <span>{t('recapDayLabel', { pct: insights.contrast3amVsDay.daySharePct })}</span>
            </div>
            {insights.contrast3amVsDay.dayTrack && (
              <RecapTrackChip
                urn={insights.contrast3amVsDay.dayTrack.urn}
                title={insights.contrast3amVsDay.dayTrack.title}
                artistName={insights.contrast3amVsDay.dayTrack.artistName}
                artworkUrl={insights.contrast3amVsDay.dayTrack.artworkUrl}
                durationMs={insights.contrast3amVsDay.dayTrack.durationMs}
                highlight={insights.contrast3amVsDay.dayTrack.highlight}
                onPreview={onPreview}
                compact
              />
            )}
          </div>
        </div>
      )}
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
  const { underground, timeMachine, geography } = data.insights;

  return (
    <div className="rc-act rc-act--coords">
      <div className="rc-eyebrow">{t('recapCoordsEyebrow')}</div>
      <div className="rc-cards-2x2">
        {underground && (
          <div className="rc-glass-card">
            <div className="rc-glass-card__head">{t('recapRareGem')}</div>
            <div className="rc-glass-card__val">
              {t('recapUndergroundScore', { pct: underground.undergroundScorePct })}
            </div>
            {underground.rarestGem && (
              <>
                <p className="rc-glass-card__sub">
                  {t('recapRareGemSub', {
                    plays: underground.rarestGem.plays,
                    scPlays: formatCount(underground.rarestGem.scPlayCount),
                  })}
                </p>
                <RecapTrackChip
                  urn={underground.rarestGem.track.urn}
                  title={underground.rarestGem.track.title}
                  artistName={underground.rarestGem.track.artistName}
                  artworkUrl={underground.rarestGem.track.artworkUrl}
                  durationMs={underground.rarestGem.track.durationMs}
                  highlight={underground.rarestGem.track.highlight}
                  onPreview={onPreview}
                  compact
                />
              </>
            )}
          </div>
        )}
        {timeMachine && (
          <div className="rc-glass-card">
            <div className="rc-glass-card__head">
              {t('recapMedianYear', { year: timeMachine.medianReleaseYear })}
            </div>
            <div className="rc-glass-card__val">
              {t('recapMusicAge', { years: timeMachine.musicAgeYears })}
            </div>
            <div className="rc-decades">
              {timeMachine.decades.slice(0, 5).map((d) => (
                <div key={d.decade} className="rc-decade-row">
                  <span className="rc-mono-num">{d.decade}s</span>
                  <div className="rc-decade-row__bar">
                    <div
                      className="rc-decade-row__fill"
                      style={{ width: `${Math.max(4, d.sharePct)}%` }}
                    />
                  </div>
                  <span className="rc-mono-num">{d.sharePct}%</span>
                </div>
              ))}
            </div>
          </div>
        )}
        {geography && (
          <div className="rc-glass-card rc-glass-card--wide">
            <div className="rc-glass-card__head">
              <GlobeIcon size={15} />
              <span>
                {t('recapCountries', { count: geography.countriesCount })} ·{' '}
                {t('recapLanguages', { count: geography.languagesCount })}
              </span>
            </div>
            <div className="rc-pill-row">
              {geography.topCountries.slice(0, 6).map((c) => (
                <span key={c.code} className="rc-pill">
                  <strong>{c.code}</strong> · {c.sharePct}%
                  {c.topArtistName ? ` (${c.topArtistName})` : ''}
                </span>
              ))}
            </div>
          </div>
        )}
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

  return (
    <div className="rc-act rc-act--finale" onClick={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapFinaleEyebrow')}</div>
      <div className="rc-finale__dna">{data.archetype.dnaCode}</div>
      <h2 className="rc-finale__title">{t(meta.title)}</h2>
      <p className="rc-lead">{t(meta.desc)}</p>

      <div className="rc-pill-row">
        {data.archetype.traits.map((trait) => (
          <span key={trait} className="rc-pill is-accent">
            {t(traitLabelKey(trait))}
          </span>
        ))}
      </div>

      {data.badges.length > 0 && (
        <div className="rc-badges-strip">
          {data.badges.slice(0, 6).map((b) => (
            <div key={b.id} className={`rc-badge rc-badge--${b.tier}`}>
              <span className="rc-badge__name">{t(badgeLabelKey(b.id))}</span>
              <span className="rc-badge__val">{b.value}</span>
            </div>
          ))}
        </div>
      )}

      <div className="rc-finale__actions">
        <Button
          variant="primary"
          icon={<IdCardIcon size={15} />}
          onClick={() => void rpc('ui.recap_set_mode', { mode: 'studio' }).catch(() => {})}
        >
          {t('recapFinaleStudio')}
        </Button>
        <Button
          variant="default"
          icon={<CompassIcon size={15} />}
          onClick={() => void rpc('ui.recap_set_mode', { mode: 'explorer' }).catch(() => {})}
        >
          {t('recapFinaleExplore')}
        </Button>
        <Button variant="ghost" icon={<RotateCcwIcon size={14} />} onClick={onRestart}>
          {t('recapFinaleReplay')}
        </Button>
      </div>
    </div>
  );
});
