import { memo } from 'react';
import { useSlice } from '../core';
import type { ListenerKind, RecapSlideKind, RecapSummary } from '../core/gen/rpc';
import { type MessageKey, useLang, useT } from '../i18n';
import { StarCta } from '../star-moments';
import { imageProxyUrl, SafeImg } from '../ui';
import { RecapShareCard } from './RecapShareCard';
import './RecapSlides.css';

const KIND_TITLE: Record<ListenerKind, MessageKey> = {
  night: 'recapKindNight',
  morning: 'recapKindMorning',
  day: 'recapKindDay',
  evening: 'recapKindEvening',
};

const KIND_SHARE: Record<ListenerKind, MessageKey> = {
  night: 'recapKindShareNight',
  morning: 'recapKindShareMorning',
  day: 'recapKindShareDay',
  evening: 'recapKindShareEvening',
};

function weekdayName(lang: string, index: number): string {
  const monday = new Date(Date.UTC(2024, 0, 1 + (index % 7)));
  try {
    return new Intl.DateTimeFormat(lang, { weekday: 'long', timeZone: 'UTC' }).format(monday);
  } catch {
    return String(index + 1);
  }
}

function hourLabel(lang: string, hour: number): string {
  const d = new Date(Date.UTC(2024, 0, 1, hour % 24, 0));
  try {
    return new Intl.DateTimeFormat(lang, {
      hour: 'numeric',
      minute: '2-digit',
      timeZone: 'UTC',
    }).format(d);
  } catch {
    return `${hour}:00`;
  }
}

export const RecapSlide = memo(function RecapSlide({
  kind,
  summary,
  shareText,
  shareCopied,
  onRestart,
}: {
  kind: RecapSlideKind;
  summary: RecapSummary;
  shareText: string;
  shareCopied: boolean;
  onRestart: () => void;
}) {
  const t = useT();
  const lang = useLang();
  const premium = useSlice('auth.session', (s) => s?.premium ?? false);
  const fmt = new Intl.NumberFormat(lang);

  if (kind === 'intro') {
    return (
      <div className="rc-frame">
        <div className="rc-eyebrow">SoundCloud Desktop</div>
        <div className="rc-giant rc-giant--hero">{summary.year}</div>
        <div className="rc-sub">{t('recapIntro')}</div>
      </div>
    );
  }

  if (kind === 'time') {
    return (
      <div className="rc-frame">
        <div className="rc-eyebrow">{t('recapListeningTime')}</div>
        <div className="rc-giant">{fmt.format(summary.minutes)}</div>
        <div className="rc-unit">{t('recapMinutes')}</div>
        {summary.days > 0 && (
          <div className="rc-sub">{t('recapDays', { count: summary.days })}</div>
        )}
      </div>
    );
  }

  if (kind === 'artist' && summary.topArtist) {
    const cover = imageProxyUrl(summary.topArtist.artworkUrl, 't500x500');
    return (
      <div className="rc-frame">
        <div className="rc-eyebrow">{t('recapTopArtist')}</div>
        <div className="rc-artist-art">
          <SafeImg src={cover} alt="" draggable={false} />
        </div>
        <div className="rc-giant rc-giant--artist">{summary.topArtist.artistName}</div>
        <div className="rc-sub">
          {t('recapPlaysCount', {
            count: summary.topArtist.plays,
            formatted: fmt.format(summary.topArtist.plays),
          })}
        </div>
      </div>
    );
  }

  if (kind === 'tracks') {
    return (
      <div className="rc-frame">
        <div className="rc-eyebrow">{t('recapTopTracks')}</div>
        <ol className="rc-tracks">
          {summary.topTracks.slice(0, 5).map((track, i) => {
            const cover = imageProxyUrl(track.artworkUrl, 't200x200');
            return (
              <li
                key={track.trackUrn}
                className="rc-track"
                style={{ animationDelay: `${100 + i * 95}ms` }}
              >
                <span className="rc-track__num">{i + 1}</span>
                <span className="rc-track__art">
                  <SafeImg src={cover} alt="" draggable={false} />
                </span>
                <span className="rc-track__meta">
                  <span className="rc-track__title">{track.title}</span>
                  <span className="rc-track__artist">{track.artistName}</span>
                </span>
                <span className="rc-track__plays">{fmt.format(track.plays)}x</span>
              </li>
            );
          })}
        </ol>
      </div>
    );
  }

  if (kind === 'rhythm' && summary.rhythm) {
    const { rhythm } = summary;
    return (
      <div className="rc-frame">
        <div className="rc-eyebrow">{t('recapRhythm')}</div>
        <div className="rc-giant rc-giant--rhythm">{t(KIND_TITLE[rhythm.kind])}</div>
        <div className="rc-sub">{t(KIND_SHARE[rhythm.kind], { percent: rhythm.kindSharePct })}</div>
        <div className="rc-peaks">
          <div>
            <div className="rc-peaks__lbl">{t('recapPeakDay')}</div>
            <div className="rc-peaks__val">{weekdayName(lang, rhythm.peakWeekday)}</div>
          </div>
          <div>
            <div className="rc-peaks__lbl">{t('recapPeakHour')}</div>
            <div className="rc-peaks__val">{hourLabel(lang, rhythm.peakHour)}</div>
          </div>
        </div>
      </div>
    );
  }

  if (kind === 'share') {
    return <RecapShareCard summary={summary} shareText={shareText} copied={shareCopied} />;
  }

  return (
    <div className="rc-frame">
      <div className="rc-eyebrow">{summary.year}</div>
      <div className="rc-giant rc-giant--outro">{summary.nextYear}</div>
      <div className="rc-sub">{t('recapOutro', { year: summary.nextYear })}</div>
      <div className="rc-outro-acts">
        <StarCta intent="gift" />
        {!premium && <StarCta />}
        <button type="button" className="rc-again" onClick={onRestart}>
          {t('recapAgain')}
        </button>
      </div>
    </div>
  );
});
