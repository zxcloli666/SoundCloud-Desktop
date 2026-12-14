import { memo } from 'react';
import type { RecapData } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { CrownIcon, formatCount, HeartIcon, PlayIcon, ShieldIcon, StarIcon } from '../../ui';
import { RecapTrackChip } from '../RecapTrackChip';
import { formatIsoDateShort, formatMsClock } from '../types';
import type { PreviewTarget } from '../useRecapAudio';

export function signatureMomentPreview(data: RecapData): PreviewTarget | null {
  const { insights } = data;
  if (insights.dropTrap) {
    const tr = insights.dropTrap.track;
    return {
      urn: tr.urn,
      title: tr.title,
      artistName: tr.artistName,
      artworkUrl: tr.artworkUrl ?? null,
      startMs: insights.dropTrap.momentMs,
      lengthMs: 20_000,
      durationMs: tr.durationMs,
    };
  }
  const ref =
    insights.repeatStreak?.track ??
    insights.desktopCrown?.track ??
    insights.superlikeAnthem?.track ??
    insights.loveAtFirstPlay?.track ??
    insights.untouchableTrack?.track;
  if (!ref) return null;
  return {
    urn: ref.urn,
    title: ref.title,
    artistName: ref.artistName,
    artworkUrl: ref.artworkUrl ?? null,
    startMs: ref.highlight?.startMs ?? 0,
    lengthMs: ref.highlight?.lengthMs ?? 20_000,
    durationMs: ref.durationMs,
  };
}

export const ActSignatureMoment = memo(function ActSignatureMoment({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const lang = useLang();
  const { insights } = data;

  if (insights.dropTrap) {
    const trap = insights.dropTrap;
    const time = formatMsClock(trap.momentMs);
    const ratio =
      trap.track.durationMs > 0
        ? Math.max(0.06, Math.min(0.94, trap.momentMs / trap.track.durationMs))
        : 0.4;
    return (
      <div className="rc-act rc-act--drop-trap">
        <div className="rc-eyebrow">{t('recapDropTrapEyebrow')}</div>
        <div className="rc-hero-num rc-hero-num--mono">{time}</div>
        <p className="rc-lead">{t('recapDropTrapSub', { time, count: trap.rewindsCount })}</p>
        <div className="rc-drop-bar" aria-hidden="true">
          <div className="rc-drop-bar__track" />
          <div className="rc-drop-bar__pin" style={{ left: `${ratio * 100}%` }} />
        </div>
        <div className="rc-act__narrow">
          <RecapTrackChip
            urn={trap.track.urn}
            title={trap.track.title}
            artistName={trap.track.artistName}
            artworkUrl={trap.track.artworkUrl}
            durationMs={trap.track.durationMs}
            highlight={{ startMs: trap.momentMs, lengthMs: 20_000 }}
            onPreview={onPreview}
          />
          <button
            type="button"
            className="rc-jump-btn"
            onClick={(e) => {
              e.stopPropagation();
              onPreview({
                urn: trap.track.urn,
                title: trap.track.title,
                artistName: trap.track.artistName,
                artworkUrl: trap.track.artworkUrl ?? null,
                startMs: trap.momentMs,
                lengthMs: 20_000,
                durationMs: trap.track.durationMs,
              });
            }}
          >
            <PlayIcon size={14} />
            <span>{t('recapDropTrapJump', { time })}</span>
          </button>
        </div>
      </div>
    );
  }

  if (insights.repeatStreak) {
    const streak = insights.repeatStreak;
    return (
      <div className="rc-act rc-act--moment">
        <div className="rc-eyebrow">{t('recapMomentEyebrow')}</div>
        <div className="rc-hero-num">{streak.count}x</div>
        <p className="rc-lead">
          {t('recapRepeatStreakSub', {
            count: streak.count,
            date: formatIsoDateShort(lang, streak.date),
          })}
        </p>
        <div className="rc-act__narrow">
          <RecapTrackChip
            urn={streak.track.urn}
            title={streak.track.title}
            artistName={streak.track.artistName}
            artworkUrl={streak.track.artworkUrl}
            durationMs={streak.track.durationMs}
            highlight={streak.track.highlight}
            onPreview={onPreview}
          />
        </div>
      </div>
    );
  }

  if (insights.desktopCrown) {
    const crown = insights.desktopCrown;
    const pct = Math.min(100, Math.max(1, Math.round(crown.sharePct)));
    return (
      <div className="rc-act rc-act--crown">
        <div className="rc-eyebrow">{t('recapCrownEyebrow')}</div>
        <div className="rc-crown-badge">
          <CrownIcon size={28} />
        </div>
        <div className="rc-hero-num">{pct}%</div>
        <p className="rc-lead">
          {crown.isSoleListener ? t('recapCrownSole') : t('recapCrownShare', { pct })}
        </p>
        <div className="rc-mono-foot">
          {t('recapCrownCounts', {
            user: formatCount(crown.userPlays),
            total: formatCount(crown.totalDesktopPlays),
          })}
        </div>
        <div className="rc-act__narrow">
          <RecapTrackChip
            urn={crown.track.urn}
            title={crown.track.title}
            artistName={crown.track.artistName}
            artworkUrl={crown.track.artworkUrl}
            durationMs={crown.track.durationMs}
            highlight={crown.track.highlight}
            onPreview={onPreview}
          />
        </div>
      </div>
    );
  }

  if (insights.superlikeAnthem) {
    const anthem = insights.superlikeAnthem;
    return (
      <div className="rc-act rc-act--moment">
        <div className="rc-eyebrow">{t('recapSuperlikeAnthemTitle')}</div>
        <div className="rc-crown-badge">
          <StarIcon size={26} filled />
        </div>
        <div className="rc-hero-num">{formatCount(anthem.plays)}x</div>
        <p className="rc-lead">{t('recapSuperlikeAnthemSub', { plays: anthem.plays })}</p>
        <div className="rc-act__narrow">
          <RecapTrackChip
            urn={anthem.track.urn}
            title={anthem.track.title}
            artistName={anthem.track.artistName}
            artworkUrl={anthem.track.artworkUrl}
            durationMs={anthem.track.durationMs}
            highlight={anthem.track.highlight}
            onPreview={onPreview}
          />
        </div>
      </div>
    );
  }

  if (insights.loveAtFirstPlay) {
    const love = insights.loveAtFirstPlay;
    return (
      <div className="rc-act rc-act--moment">
        <div className="rc-eyebrow">{t('recapObsessionLove')}</div>
        <div className="rc-crown-badge">
          <HeartIcon size={26} />
        </div>
        <div className="rc-hero-num">{love.secondsToLike}s</div>
        <p className="rc-lead">{t('recapObsessionLoveSec', { sec: love.secondsToLike })}</p>
        <div className="rc-act__narrow">
          <RecapTrackChip
            urn={love.track.urn}
            title={love.track.title}
            artistName={love.track.artistName}
            artworkUrl={love.track.artworkUrl}
            durationMs={love.track.durationMs}
            highlight={love.track.highlight}
            onPreview={onPreview}
          />
        </div>
      </div>
    );
  }

  if (insights.untouchableTrack) {
    const unt = insights.untouchableTrack;
    return (
      <div className="rc-act rc-act--moment">
        <div className="rc-eyebrow">{t('recapObsessionUntouchable')}</div>
        <div className="rc-crown-badge">
          <ShieldIcon size={26} />
        </div>
        <div className="rc-hero-num">{unt.avgCompletionPct}%</div>
        <p className="rc-lead">
          {t('recapObsessionUntouchableSub', {
            plays: unt.plays,
            pct: unt.avgCompletionPct,
          })}
        </p>
        <div className="rc-act__narrow">
          <RecapTrackChip
            urn={unt.track.urn}
            title={unt.track.title}
            artistName={unt.track.artistName}
            artworkUrl={unt.track.artworkUrl}
            durationMs={unt.track.durationMs}
            highlight={unt.track.highlight}
            onPreview={onPreview}
          />
        </div>
      </div>
    );
  }

  return null;
});
