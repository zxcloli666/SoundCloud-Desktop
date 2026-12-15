import { memo } from 'react';
import { rpc } from '../../core';
import type { RecapData, RecapQuizState } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { navigate } from '../../router';
import {
  Avatar,
  CheckIcon,
  CrownIcon,
  formatCount,
  imageProxyUrl,
  MusicNoteIcon,
  PlayIcon,
  SafeImg,
  SparklesIcon,
} from '../../ui';
import { formatIsoDateShort, formatTopPct } from '../types';
import type { PreviewTarget } from '../useRecapAudio';

export const ActOpening = memo(function ActOpening({ data }: { data: RecapData }) {
  const t = useT();
  const covers: typeof data.topTracks = [];
  const seenArt = new Set<string>();
  for (const tr of data.topTracks.slice(0, 12)) {
    const key = tr.artworkUrl || tr.urn;
    if (seenArt.has(key)) continue;
    seenArt.add(key);
    covers.push(tr);
    if (covers.length === 3) break;
  }
  if (covers.length < 3) {
    for (const tr of data.topTracks) {
      if (covers.some((c) => c.urn === tr.urn)) continue;
      covers.push(tr);
      if (covers.length === 3) break;
    }
  }
  const firstTrack = data.insights.firstTrackOfYear?.track ?? null;

  return (
    <div className="rc-act rc-act--opening">
      <div className="rc-eyebrow">{t('recapActOpeningEyebrow')}</div>
      <div className="rc-opening__year">{data.year}</div>
      <div className="rc-dna-chip">{data.archetype.dnaCode}</div>
      <p className="rc-lead">{t('recapActOpeningSub', { year: data.year })}</p>
      {firstTrack && (
        <div className="rc-pill-row">
          <span className="rc-pill rc-pill--clamp">
            {t('recapFirstTrackHook', {
              artist: firstTrack.artistName,
              title: firstTrack.title,
            })}
          </span>
        </div>
      )}
      {covers.length > 0 && (
        <div className="rc-triptych">
          {covers.map((tr, i) => {
            const img = imageProxyUrl(tr.artworkUrl ?? null, 't500x500');
            return (
              <div key={tr.urn} className={`rc-triptych__card rc-triptych__card--${i}`}>
                {img ? (
                  <SafeImg src={img} alt={tr.title} decoding="async" />
                ) : (
                  <MusicNoteIcon size={28} />
                )}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
});

export const ActScale = memo(function ActScale({ data }: { data: RecapData }) {
  const t = useT();
  const { totals } = data;
  const delta = totals.prevYear?.minutesDeltaPct;
  const topPct = totals.topListenerPct;
  const beatPct = topPct != null ? Math.max(1, Math.min(99, Math.round(100 - topPct))) : null;

  return (
    <div className="rc-act rc-act--scale">
      <div className="rc-eyebrow">{t('recapActScaleEyebrow')}</div>
      <div className="rc-hero-num">{formatCount(totals.minutes)}</div>
      <div className="rc-hero-unit">{t('recapMinutes')}</div>
      {topPct != null && (
        <div className="rc-rank-banner">
          <SparklesIcon size={15} />
          <span>
            {topPct <= 5
              ? t('recapTopListenerBadge', { pct: formatTopPct(topPct) })
              : t('recapMoreThanListeners', { pct: beatPct ?? 80 })}
          </span>
        </div>
      )}
      <div className="rc-scale-strip">
        <div className="rc-scale-stat">
          <span className="rc-scale-stat__val">{formatCount(totals.hours)}</span>
          <span className="rc-scale-stat__lbl">
            {t('recapScaleHours', { hours: formatCount(totals.hours) }).replace(
              /^[0-9.,\s]+/,
              '',
            ) || t('recapScaleHours', { hours: formatCount(totals.hours) })}
          </span>
        </div>
        <div className="rc-scale-stat">
          <span className="rc-scale-stat__val">{formatCount(totals.activeDays)}</span>
          <span className="rc-scale-stat__lbl">{t('recapScaleActiveDays')}</span>
        </div>
        <div className="rc-scale-stat">
          <span className="rc-scale-stat__val">{formatCount(totals.uniqueTracks)}</span>
          <span className="rc-scale-stat__lbl">{t('recapScaleTracks')}</span>
        </div>
      </div>
      {typeof delta === 'number' && delta !== 0 && totals.prevYear && (
        <div className="rc-pill-row">
          <span className={delta > 0 ? 'rc-pill is-pos' : 'rc-pill is-neg'}>
            {delta > 0
              ? t('recapScalePrevUp', { pct: delta, year: totals.prevYear.year })
              : t('recapScalePrevDown', { pct: delta, year: totals.prevYear.year })}
          </span>
        </div>
      )}
    </div>
  );
});

export const ActQuiz = memo(function ActQuiz({
  data,
  quizState,
  kind,
}: {
  data: RecapData;
  quizState: RecapQuizState;
  kind: 'track' | 'artist';
}) {
  const t = useT();
  const quiz = data.quiz;
  if (!quiz) return null;

  const pickTrack = (choice: string) => {
    void rpc('ui.recap_quiz_pick', { kind: 'track', choice }).catch(() => {});
  };
  const pickArtist = (choice: string) => {
    void rpc('ui.recap_quiz_pick', { kind: 'artist', choice }).catch(() => {});
  };

  if (kind === 'track') {
    const picked = quizState.trackPick;
    const isRight = picked === quiz.correctTrackUrn;
    const winner = quiz.topTrackChoices.find((c) => c.urn === quiz.correctTrackUrn);
    return (
      <div className="rc-act rc-act--quiz" onPointerDown={(e) => e.stopPropagation()}>
        <div className="rc-eyebrow">{t('recapQuizEyebrow')}</div>
        <h2 className="rc-title">{t('recapQuizTrackPrompt', { year: data.year })}</h2>
        <div className="rc-quiz-grid">
          {quiz.topTrackChoices.map((opt) => {
            const art = imageProxyUrl(opt.artworkUrl ?? null, 't200x200');
            const isCorrectOpt = opt.urn === quiz.correctTrackUrn;
            const isPickedOpt = picked === opt.urn;
            let cls = 'rc-quiz-opt';
            if (picked) {
              if (isCorrectOpt) cls += ' is-correct';
              else if (isPickedOpt) cls += ' is-wrong';
              else cls += ' is-dim';
            }
            return (
              <button
                key={opt.urn}
                type="button"
                className={cls}
                disabled={Boolean(picked)}
                onClick={() => pickTrack(opt.urn)}
              >
                <span className="rc-quiz-opt__art">
                  {art ? (
                    <SafeImg src={art} alt="" decoding="async" />
                  ) : (
                    <MusicNoteIcon size={16} />
                  )}
                </span>
                <span className="rc-quiz-opt__copy">
                  <span className="rc-quiz-opt__name">{opt.title}</span>
                  <span className="rc-quiz-opt__sub">{opt.artistName}</span>
                </span>
                {picked && isCorrectOpt && <CheckIcon size={16} />}
              </button>
            );
          })}
        </div>
        {picked && winner && (
          <div className={isRight ? 'rc-quiz-result is-win' : 'rc-quiz-result'}>
            <strong>{isRight ? t('recapQuizRight') : t('recapQuizWrong')}</strong> ·{' '}
            {t('recapQuizReveal', { name: `${winner.artistName} - ${winner.title}` })}
          </div>
        )}
      </div>
    );
  }

  const picked = quizState.artistPick;
  const isRight = picked === quiz.correctArtistKey;
  const winner = quiz.topArtistChoices.find((c) => c.artistKey === quiz.correctArtistKey);
  return (
    <div className="rc-act rc-act--quiz" onPointerDown={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapQuizEyebrow')}</div>
      <h2 className="rc-title">{t('recapQuizArtistPrompt')}</h2>
      <div className="rc-quiz-grid">
        {quiz.topArtistChoices.map((opt) => {
          const isCorrectOpt = opt.artistKey === quiz.correctArtistKey;
          const isPickedOpt = picked === opt.artistKey;
          let cls = 'rc-quiz-opt';
          if (picked) {
            if (isCorrectOpt) cls += ' is-correct';
            else if (isPickedOpt) cls += ' is-wrong';
            else cls += ' is-dim';
          }
          return (
            <button
              key={opt.artistKey}
              type="button"
              className={cls}
              disabled={Boolean(picked)}
              onClick={() => pickArtist(opt.artistKey)}
            >
              <Avatar
                src={imageProxyUrl(opt.avatarUrl ?? null, 't200x200')}
                alt={opt.name}
                size={40}
              />
              <span className="rc-quiz-opt__copy">
                <span className="rc-quiz-opt__name">{opt.name}</span>
              </span>
              {picked && isCorrectOpt && <CheckIcon size={16} />}
            </button>
          );
        })}
      </div>
      {picked && winner && (
        <div className={isRight ? 'rc-quiz-result is-win' : 'rc-quiz-result'}>
          <strong>{isRight ? t('recapQuizRight') : t('recapQuizWrong')}</strong> ·{' '}
          {t('recapQuizReveal', { name: winner.name })}
        </div>
      )}
    </div>
  );
});

export const ActTopArtist = memo(function ActTopArtist({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const lang = useLang();
  const artist = data.topArtists[0];
  if (!artist) return null;

  const openArtist = () => {
    if (artist.canonicalId) navigate(`/artist/${encodeURIComponent(artist.canonicalId)}`);
    else if (artist.artistUrn) navigate(`/user/${encodeURIComponent(artist.artistUrn)}`);
  };

  return (
    <div className="rc-act rc-act--top-artist">
      <div className="rc-eyebrow">{t('recapTopArtistEyebrow')}</div>
      <div className="rc-artist-spot">
        <Avatar
          src={imageProxyUrl(artist.avatarUrl ?? null, 't500x500')}
          alt={artist.name}
          size={146}
        />
      </div>
      <button
        type="button"
        className="rc-title-btn"
        onClick={(e) => {
          e.stopPropagation();
          openArtist();
        }}
      >
        {artist.name}
      </button>
      {artist.topListenerPct != null && (
        <div className="rc-rank-banner">
          <CrownIcon size={15} />
          <span>{t('recapTopListenerBadge', { pct: formatTopPct(artist.topListenerPct) })}</span>
        </div>
      )}
      <div className="rc-pill-row">
        <span className="rc-pill is-accent">
          {t('recapPlaysCount', { formatted: formatCount(artist.plays) })}
        </span>
        <span className="rc-pill">
          {t('recapTopArtistShare', { pct: Math.round(artist.shareOfPlaysPct) })}
        </span>
        <span className="rc-pill">{t('recapTopArtistTracks', { count: artist.uniqueTracks })}</span>
      </div>
      <div className="rc-mono-foot">
        {t('recapTopArtistFirstMet', { date: formatIsoDateShort(lang, artist.firstPlayedAt) })}
      </div>
      {artist.topTrackUrn && artist.topTrackTitle && (
        <button
          type="button"
          className="rc-jump-btn"
          onClick={(e) => {
            e.stopPropagation();
            onPreview({
              urn: artist.topTrackUrn!,
              title: artist.topTrackTitle,
              artistName: artist.name,
              artworkUrl: artist.topTrackArtworkUrl ?? artist.avatarUrl ?? null,
              startMs: artist.topTrackHighlight?.startMs ?? 0,
              lengthMs: artist.topTrackHighlight?.lengthMs ?? 20_000,
            });
          }}
        >
          <PlayIcon size={14} />
          <span>{artist.topTrackTitle}</span>
        </button>
      )}
    </div>
  );
});

export const ActTopArtists = memo(function ActTopArtists({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const artists = data.topArtists.slice(0, 5);
  if (artists.length < 2) return null;

  return (
    <div className="rc-act rc-act--top-list" onPointerDown={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapTopArtistsTitle')}</div>
      <div className="rc-top-list">
        {artists.map((ar, idx) => {
          const route = ar.canonicalId
            ? `/artist/${encodeURIComponent(ar.canonicalId)}`
            : ar.artistUrn
              ? `/user/${encodeURIComponent(ar.artistUrn)}`
              : null;
          return (
            <div
              key={ar.artistKey}
              className={idx === 0 ? 'rc-top-row is-first' : 'rc-top-row'}
              role={route ? 'button' : undefined}
              tabIndex={route ? 0 : undefined}
              onClick={() => route && navigate(route)}
              onPointerDown={(e) => e.stopPropagation()}
              onKeyDown={(e) => {
                if (route && (e.key === 'Enter' || e.key === ' ')) {
                  e.preventDefault();
                  navigate(route);
                }
              }}
            >
              <span className="rc-top-row__rank">0{idx + 1}</span>
              <Avatar
                src={imageProxyUrl(ar.avatarUrl ?? null, 't200x200')}
                alt={ar.name}
                size={42}
              />
              <div className="rc-top-row__copy">
                <div className="rc-top-row__name">{ar.name}</div>
                <div className="rc-top-row__sub">
                  {t('recapPlaysCount', { formatted: formatCount(ar.plays) })} ·{' '}
                  {t('recapTopArtistTracks', { count: ar.uniqueTracks })}
                </div>
              </div>
              {ar.topListenerPct != null && (
                <span className="rc-pct-chip">
                  {t('recapTopPctShort', { pct: formatTopPct(ar.topListenerPct) })}
                </span>
              )}
              {ar.topTrackUrn && (
                <button
                  type="button"
                  className="rc-top-row__play"
                  aria-label={t('recapPreview')}
                  onClick={(e) => {
                    e.stopPropagation();
                    onPreview({
                      urn: ar.topTrackUrn!,
                      title: ar.topTrackTitle ?? ar.name,
                      artistName: ar.name,
                      artworkUrl: ar.topTrackArtworkUrl ?? ar.avatarUrl ?? null,
                      startMs: ar.topTrackHighlight?.startMs ?? 0,
                      lengthMs: ar.topTrackHighlight?.lengthMs ?? 20_000,
                    });
                  }}
                >
                  <PlayIcon size={12} />
                </button>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
});

export const ActTopTrack = memo(function ActTopTrack({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const lang = useLang();
  const track = data.topTracks[0];
  if (!track) return null;
  const art = imageProxyUrl(track.artworkUrl ?? null, 't500x500');
  const soleListener =
    data.insights.desktopCrown?.track.urn === track.urn &&
    data.insights.desktopCrown.isSoleListener;

  return (
    <div className="rc-act rc-act--top-track">
      <div className="rc-eyebrow">{t('recapTopTrackEyebrow')}</div>
      <div className="rc-track-spot">
        <div className="rc-track-spot__cover">
          {art ? (
            <SafeImg src={art} alt={track.title} decoding="async" />
          ) : (
            <MusicNoteIcon size={36} />
          )}
          <button
            type="button"
            className="rc-track-spot__play"
            aria-label={t('recapPreview')}
            onClick={(e) => {
              e.stopPropagation();
              onPreview({
                urn: track.urn,
                title: track.title,
                artistName: track.artistName,
                artworkUrl: track.artworkUrl ?? null,
                startMs: track.highlight?.startMs ?? 0,
                lengthMs: track.highlight?.lengthMs ?? 20_000,
                durationMs: track.durationMs,
              });
            }}
          >
            <PlayIcon size={20} />
          </button>
        </div>
        <div className="rc-track-spot__info">
          <div className="rc-track-spot__rank">#01</div>
          <button
            type="button"
            className="rc-title-btn rc-title-btn--left"
            onClick={(e) => {
              e.stopPropagation();
              navigate(`/track/${encodeURIComponent(track.urn)}`);
            }}
          >
            {track.title}
          </button>
          <div className="rc-track-spot__artist">{track.artistName}</div>
          {track.topListenerPct != null ? (
            <div className="rc-rank-banner rc-rank-banner--left">
              <CrownIcon size={14} />
              <span>{t('recapTopListenerBadge', { pct: formatTopPct(track.topListenerPct) })}</span>
            </div>
          ) : soleListener ? (
            <div className="rc-rank-banner rc-rank-banner--left">
              <CrownIcon size={14} />
              <span>{t('recapCrownSole')}</span>
            </div>
          ) : null}
          <div className="rc-pill-row rc-pill-row--left">
            <span className="rc-pill is-accent">
              {t('recapPlaysCount', { formatted: formatCount(track.plays) })}
            </span>
            {track.peakDay && track.peakDayPlays >= 3 && (
              <span className="rc-pill">
                {t('recapTopTrackPeakDay', {
                  date: formatIsoDateShort(lang, track.peakDay),
                  plays: track.peakDayPlays,
                })}
              </span>
            )}
          </div>
          <div className="rc-mono-foot">
            {t('recapTopTrackFirstMet', {
              date: formatIsoDateShort(lang, track.firstPlayedAt),
            })}
          </div>
        </div>
      </div>
      {track.lyricLine && <blockquote className="rc-lyric">"{track.lyricLine.text}"</blockquote>}
    </div>
  );
});

export const ActTopTracks = memo(function ActTopTracks({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const tracks = data.topTracks.slice(0, 5);
  if (tracks.length < 2) return null;

  return (
    <div className="rc-act rc-act--top-list" onPointerDown={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapTopTracksTitle')}</div>
      <div className="rc-top-list">
        {tracks.map((tr, idx) => {
          const art = imageProxyUrl(tr.artworkUrl ?? null, 't200x200');
          return (
            <div
              key={tr.urn}
              className={idx === 0 ? 'rc-top-row is-first' : 'rc-top-row'}
              role="button"
              tabIndex={0}
              onClick={() => navigate(`/track/${encodeURIComponent(tr.urn)}`)}
              onPointerDown={(e) => e.stopPropagation()}
              onKeyDown={(e) => {
                if (e.key === 'Enter' || e.key === ' ') {
                  e.preventDefault();
                  navigate(`/track/${encodeURIComponent(tr.urn)}`);
                }
              }}
            >
              <span className="rc-top-row__rank">0{idx + 1}</span>
              <div className="rc-top-row__art">
                {art ? <SafeImg src={art} alt="" decoding="async" /> : <MusicNoteIcon size={16} />}
              </div>
              <div className="rc-top-row__copy">
                <div className="rc-top-row__name">{tr.title}</div>
                <div className="rc-top-row__sub">{tr.artistName}</div>
              </div>
              {tr.topListenerPct != null && (
                <span className="rc-pct-chip">
                  {t('recapTopPctShort', { pct: formatTopPct(tr.topListenerPct) })}
                </span>
              )}
              <span className="rc-top-row__count">{formatCount(tr.plays)}x</span>
              <button
                type="button"
                className="rc-top-row__play"
                aria-label={t('recapPreview')}
                onClick={(e) => {
                  e.stopPropagation();
                  onPreview({
                    urn: tr.urn,
                    title: tr.title,
                    artistName: tr.artistName,
                    artworkUrl: tr.artworkUrl ?? null,
                    startMs: tr.highlight?.startMs ?? 0,
                    lengthMs: tr.highlight?.lengthMs ?? 20_000,
                    durationMs: tr.durationMs,
                  });
                }}
              >
                <PlayIcon size={12} />
              </button>
            </div>
          );
        })}
      </div>
    </div>
  );
});
