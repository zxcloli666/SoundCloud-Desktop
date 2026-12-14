import { memo } from 'react';
import { rpc } from '../../core';
import type { RecapData, RecapQuizState } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { navigate } from '../../router';
import {
  Avatar,
  CheckIcon,
  formatCount,
  imageProxyUrl,
  MusicNoteIcon,
  PlayIcon,
  QuoteIcon,
  SafeImg,
} from '../../ui';
import { formatIsoDateShort } from '../types';
import type { PreviewTarget } from '../useRecapAudio';

export const ActOpening = memo(function ActOpening({ data }: { data: RecapData }) {
  const t = useT();
  const topCovers = data.topTracks
    .slice(0, 3)
    .map((tr) => imageProxyUrl(tr.artworkUrl ?? null, 't300x300'))
    .filter((u): u is string => Boolean(u));

  return (
    <div className="rc-act rc-act--opening">
      <div className="rc-eyebrow">{t('recapActOpeningEyebrow')}</div>
      <div className="rc-opening__year">{data.year}</div>
      <div className="rc-opening__dna">{data.archetype.dnaCode}</div>
      <p className="rc-lead">{t('recapActOpeningSub', { year: data.year })}</p>
      {topCovers.length > 0 && (
        <div className="rc-opening__triptych" aria-hidden="true">
          {topCovers.map((src, i) => (
            <div key={src} className={`rc-opening__tile rc-opening__tile--${i}`}>
              <SafeImg src={src} alt="" decoding="async" />
            </div>
          ))}
        </div>
      )}
    </div>
  );
});

export const ActScale = memo(function ActScale({ data }: { data: RecapData }) {
  const t = useT();
  const { totals } = data;
  const delta = totals.prevYear?.minutesDeltaPct ?? null;

  return (
    <div className="rc-act rc-act--scale">
      <div className="rc-eyebrow">{t('recapActScaleEyebrow')}</div>
      <div className="rc-hero-num">{formatCount(totals.minutes)}</div>
      <div className="rc-hero-unit">{t('recapMinutes')}</div>
      <div className="rc-pill-row">
        <span className="rc-pill">
          {t('recapScaleHours', { hours: formatCount(totals.hours) })}
        </span>
        {totals.days > 0 && (
          <span className="rc-pill">{t('recapDays', { count: totals.days })}</span>
        )}
        {totals.prevYear && delta !== null && (
          <span className={delta >= 0 ? 'rc-pill is-pos' : 'rc-pill is-neg'}>
            {delta >= 0
              ? t('recapScalePrevUp', { pct: delta, year: totals.prevYear.year })
              : t('recapScalePrevDown', { pct: delta, year: totals.prevYear.year })}
          </span>
        )}
      </div>
      <div className="rc-stat-grid">
        <div className="rc-stat-cell">
          <div className="rc-stat-cell__val">{formatCount(totals.plays)}</div>
          <div className="rc-stat-cell__lbl">{t('recapSharePlays')}</div>
        </div>
        <div className="rc-stat-cell">
          <div className="rc-stat-cell__val">{formatCount(totals.uniqueTracks)}</div>
          <div className="rc-stat-cell__lbl">{t('recapScaleTracks')}</div>
        </div>
        <div className="rc-stat-cell">
          <div className="rc-stat-cell__val">{formatCount(totals.uniqueArtists)}</div>
          <div className="rc-stat-cell__lbl">{t('recapScaleArtists')}</div>
        </div>
        <div className="rc-stat-cell">
          <div className="rc-stat-cell__val">{totals.activeDays}</div>
          <div className="rc-stat-cell__lbl">{t('recapScaleActiveDays')}</div>
        </div>
        <div className="rc-stat-cell">
          <div className="rc-stat-cell__val">{totals.avgCompletionPct}%</div>
          <div className="rc-stat-cell__lbl">{t('recapScaleCompletion')}</div>
        </div>
        <div className="rc-stat-cell">
          <div className="rc-stat-cell__val">{formatCount(totals.likesAdded)}</div>
          <div className="rc-stat-cell__lbl">{t('recapScaleLikes')}</div>
        </div>
      </div>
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

  const pickTrack = (urn: string) => {
    void rpc('ui.recap_quiz_pick', { kind: 'track', choice: urn }).catch(() => {});
  };
  const pickArtist = (key: string) => {
    void rpc('ui.recap_quiz_pick', { kind: 'artist', choice: key }).catch(() => {});
  };

  if (kind === 'track' && quiz.topTrackChoices.length >= 2) {
    const picked = quizState.trackPick;
    const correct = quiz.correctTrackUrn;
    const winner = quiz.topTrackChoices.find((c) => c.urn === correct);
    return (
      <div className="rc-act rc-act--quiz" onClick={(e) => e.stopPropagation()}>
        <div className="rc-eyebrow">{t('recapQuizEyebrow')}</div>
        <h2 className="rc-act-title">{t('recapQuizTrackPrompt', { year: data.year })}</h2>
        <div className="rc-quiz-grid">
          {quiz.topTrackChoices.map((opt) => {
            const isCorrect = opt.urn === correct;
            const isPicked = opt.urn === picked;
            const cls = picked
              ? isCorrect
                ? 'rc-quiz-opt is-correct'
                : isPicked
                  ? 'rc-quiz-opt is-wrong'
                  : 'rc-quiz-opt is-dim'
              : 'rc-quiz-opt';
            const art = imageProxyUrl(opt.artworkUrl ?? null, 't200x200');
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
                {picked && isCorrect && (
                  <span className="rc-quiz-opt__mark">
                    <CheckIcon size={14} />
                  </span>
                )}
              </button>
            );
          })}
        </div>
        {picked && winner && (
          <div className="rc-quiz-result">
            <strong>{picked === correct ? t('recapQuizRight') : t('recapQuizWrong')}</strong>
            <span>
              {' '}
              · {t('recapQuizReveal', { name: `${winner.artistName} - ${winner.title}` })}
            </span>
          </div>
        )}
      </div>
    );
  }

  const picked = quizState.artistPick;
  const correct = quiz.correctArtistKey;
  const winner = quiz.topArtistChoices.find((c) => c.artistKey === correct);

  return (
    <div className="rc-act rc-act--quiz" onClick={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapQuizEyebrow')}</div>
      <h2 className="rc-act-title">{t('recapQuizArtistPrompt')}</h2>
      <div className="rc-quiz-grid">
        {quiz.topArtistChoices.map((opt) => {
          const isCorrect = opt.artistKey === correct;
          const isPicked = opt.artistKey === picked;
          const cls = picked
            ? isCorrect
              ? 'rc-quiz-opt is-correct'
              : isPicked
                ? 'rc-quiz-opt is-wrong'
                : 'rc-quiz-opt is-dim'
            : 'rc-quiz-opt';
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
              {picked && isCorrect && (
                <span className="rc-quiz-opt__mark">
                  <CheckIcon size={14} />
                </span>
              )}
            </button>
          );
        })}
      </div>
      {picked && winner && (
        <div className="rc-quiz-result">
          <strong>{picked === correct ? t('recapQuizRight') : t('recapQuizWrong')}</strong>
          <span> · {t('recapQuizReveal', { name: winner.name })}</span>
        </div>
      )}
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

  return (
    <div className="rc-act rc-act--top-track">
      <div className="rc-eyebrow">{t('recapTopTrackEyebrow')}</div>
      <div className="rc-spotlight">
        <button
          type="button"
          className="rc-spotlight__cover"
          onClick={(e) => {
            e.stopPropagation();
            onPreview({
              urn: track.urn,
              startMs: track.highlight?.startMs ?? 0,
              lengthMs: track.highlight?.lengthMs ?? 20_000,
              durationMs: track.durationMs,
            });
          }}
        >
          {art ? <SafeImg src={art} alt="" decoding="async" /> : <MusicNoteIcon size={36} />}
          <span className="rc-spotlight__play">
            <PlayIcon size={18} />
          </span>
        </button>
        <div className="rc-spotlight__info">
          <div className="rc-spotlight__rank">#01</div>
          <h2 className="rc-spotlight__title">{track.title}</h2>
          <div className="rc-spotlight__artist">{track.artistName}</div>
          <div className="rc-pill-row">
            <span className="rc-pill is-accent">
              {t('recapPlaysCount', { formatted: formatCount(track.plays) })}
            </span>
            <span className="rc-pill">
              {t('recapTopTrackCompletion', { pct: track.avgCompletionPct })}
            </span>
            {track.peakDay && (
              <span className="rc-pill">
                {t('recapTopTrackPeakDay', {
                  date: formatIsoDateShort(lang, track.peakDay),
                  plays: track.peakDayPlays,
                })}
              </span>
            )}
            {track.desktopSharePct && track.desktopSharePct >= 1 ? (
              <span className="rc-pill">
                {t('recapTopTrackDesktopShare', { pct: Math.round(track.desktopSharePct) })}
              </span>
            ) : null}
          </div>
          <div className="rc-mono-foot">
            {t('recapTopTrackFirstMet', { date: formatIsoDateShort(lang, track.firstPlayedAt) })}
          </div>
          {track.lyricLine && (
            <blockquote className="rc-quote">
              <QuoteIcon size={14} />
              <span>{track.lyricLine.text}</span>
            </blockquote>
          )}
        </div>
      </div>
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
  const avatar = imageProxyUrl(artist.avatarUrl ?? null, 't500x500');
  const route = artist.canonicalId
    ? `/artist/${encodeURIComponent(artist.canonicalId)}`
    : artist.artistUrn
      ? `/user/${encodeURIComponent(artist.artistUrn)}`
      : null;

  return (
    <div className="rc-act rc-act--top-artist">
      <div className="rc-eyebrow">{t('recapTopArtistEyebrow')}</div>
      <div className="rc-artist-stage">
        <div className="rc-artist-stage__avatar">
          <Avatar src={avatar} alt={artist.name} size={156} />
        </div>
        <h2
          className="rc-artist-stage__name"
          onClick={(e) => {
            if (!route) return;
            e.stopPropagation();
            navigate(route);
          }}
        >
          {artist.name}
        </h2>
        <div className="rc-pill-row">
          <span className="rc-pill is-accent">
            {t('recapPlaysCount', { formatted: formatCount(artist.plays) })}
          </span>
          <span className="rc-pill">
            {t('recapTopArtistShare', { pct: Math.round(artist.shareOfPlaysPct) })}
          </span>
          <span className="rc-pill">
            {t('recapTopArtistTracks', { count: artist.uniqueTracks })}
          </span>
          {artist.longestStreakDays > 1 && (
            <span className="rc-pill">
              {t('recapTopArtistStreak', { days: artist.longestStreakDays })}
            </span>
          )}
        </div>
        <div className="rc-mono-foot">
          {t('recapTopArtistFirstMet', { date: formatIsoDateShort(lang, artist.firstPlayedAt) })}
        </div>
        {artist.topTrackUrn && artist.topTrackTitle && (
          <button
            type="button"
            className="rc-artist-anthem"
            onClick={(e) => {
              e.stopPropagation();
              onPreview({
                urn: artist.topTrackUrn!,
                startMs: artist.topTrackHighlight?.startMs ?? 0,
                lengthMs: artist.topTrackHighlight?.lengthMs ?? 20_000,
              });
            }}
          >
            <PlayIcon size={13} />
            <span>{artist.topTrackTitle}</span>
          </button>
        )}
      </div>
    </div>
  );
});
