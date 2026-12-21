import { memo } from 'react';
import type { RecapData } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { CrownIcon, formatCount, HeartIcon, PlayIcon, ShieldIcon, StarIcon } from '../../ui';
import { RecapTrackChip } from '../RecapTrackChip';
import { formatIsoDateShort, formatMsClock } from '../types';
import type { PreviewTarget } from '../useRecapAudio';

export function signatureMomentPreview(data: RecapData): PreviewTarget | null {
  const { insights } = data;
  if (insights.drop_trap) {
    const tr = insights.drop_trap.track;
    return {
      urn: tr.urn,
      title: tr.title,
      artistName: tr.artist_name,
      artworkUrl: tr.artwork_url ?? null,
      startMs: insights.drop_trap.moment_ms,
      lengthMs: 20_000,
      durationMs: tr.duration_ms,
    };
  }
  const ref =
    insights.repeat_streak?.track ??
    insights.desktop_crown?.track ??
    insights.superlike_anthem?.track ??
    insights.love_at_first_play?.track ??
    insights.untouchable_track?.track;
  if (!ref) return null;
  return {
    urn: ref.urn,
    title: ref.title,
    artistName: ref.artist_name,
    artworkUrl: ref.artwork_url ?? null,
    startMs: ref.highlight?.start_ms ?? 0,
    lengthMs: ref.highlight?.length_ms ?? 20_000,
    durationMs: ref.duration_ms,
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

  if (insights.drop_trap) {
    const trap = insights.drop_trap;
    const time = formatMsClock(trap.moment_ms);
    const ratio =
      trap.track.duration_ms > 0
        ? Math.max(0.06, Math.min(0.94, trap.moment_ms / trap.track.duration_ms))
        : 0.4;
    return (
      <div className="rc-act rc-act--drop-trap">
        <div className="rc-eyebrow">{t('recapDropTrapEyebrow')}</div>
        <div className="rc-hero-num rc-hero-num--mono">{time}</div>
        <p className="rc-lead">{t('recapDropTrapSub', { time, count: trap.rewinds_count })}</p>
        <div className="rc-drop-bar" aria-hidden="true">
          <div className="rc-drop-bar__track" />
          <div className="rc-drop-bar__pin" style={{ left: `${ratio * 100}%` }} />
        </div>
        <div className="rc-act__narrow">
          <RecapTrackChip
            urn={trap.track.urn}
            title={trap.track.title}
            artistName={trap.track.artist_name}
            artworkUrl={trap.track.artwork_url}
            durationMs={trap.track.duration_ms}
            highlight={{ start_ms: trap.moment_ms, length_ms: 20_000 }}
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
                artistName: trap.track.artist_name,
                artworkUrl: trap.track.artwork_url ?? null,
                startMs: trap.moment_ms,
                lengthMs: 20_000,
                durationMs: trap.track.duration_ms,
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

  if (insights.repeat_streak) {
    const streak = insights.repeat_streak;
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
            artistName={streak.track.artist_name}
            artworkUrl={streak.track.artwork_url}
            durationMs={streak.track.duration_ms}
            highlight={streak.track.highlight}
            onPreview={onPreview}
          />
        </div>
      </div>
    );
  }

  if (insights.desktop_crown) {
    const crown = insights.desktop_crown;
    const pct = Math.min(100, Math.max(1, Math.round(crown.share_pct)));
    return (
      <div className="rc-act rc-act--crown">
        <div className="rc-eyebrow">{t('recapCrownEyebrow')}</div>
        <div className="rc-crown-badge">
          <CrownIcon size={28} />
        </div>
        <div className="rc-hero-num">{pct}%</div>
        <p className="rc-lead">
          {crown.is_sole_listener ? t('recapCrownSole') : t('recapCrownShare', { pct })}
        </p>
        <div className="rc-mono-foot">
          {t('recapCrownCounts', {
            user: formatCount(crown.user_plays),
            total: formatCount(crown.total_desktop_plays),
          })}
        </div>
        <div className="rc-act__narrow">
          <RecapTrackChip
            urn={crown.track.urn}
            title={crown.track.title}
            artistName={crown.track.artist_name}
            artworkUrl={crown.track.artwork_url}
            durationMs={crown.track.duration_ms}
            highlight={crown.track.highlight}
            onPreview={onPreview}
          />
        </div>
      </div>
    );
  }

  if (insights.superlike_anthem) {
    const anthem = insights.superlike_anthem;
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
            artistName={anthem.track.artist_name}
            artworkUrl={anthem.track.artwork_url}
            durationMs={anthem.track.duration_ms}
            highlight={anthem.track.highlight}
            onPreview={onPreview}
          />
        </div>
      </div>
    );
  }

  if (insights.love_at_first_play) {
    const love = insights.love_at_first_play;
    return (
      <div className="rc-act rc-act--moment">
        <div className="rc-eyebrow">{t('recapObsessionLove')}</div>
        <div className="rc-crown-badge">
          <HeartIcon size={26} />
        </div>
        <div className="rc-hero-num">{love.seconds_to_like}s</div>
        <p className="rc-lead">{t('recapObsessionLoveSec', { sec: love.seconds_to_like })}</p>
        <div className="rc-act__narrow">
          <RecapTrackChip
            urn={love.track.urn}
            title={love.track.title}
            artistName={love.track.artist_name}
            artworkUrl={love.track.artwork_url}
            durationMs={love.track.duration_ms}
            highlight={love.track.highlight}
            onPreview={onPreview}
          />
        </div>
      </div>
    );
  }

  if (insights.untouchable_track) {
    const unt = insights.untouchable_track;
    return (
      <div className="rc-act rc-act--moment">
        <div className="rc-eyebrow">{t('recapObsessionUntouchable')}</div>
        <div className="rc-crown-badge">
          <ShieldIcon size={26} />
        </div>
        <div className="rc-hero-num">{unt.avg_completion_pct}%</div>
        <p className="rc-lead">
          {t('recapObsessionUntouchableSub', {
            plays: unt.plays,
            pct: unt.avg_completion_pct,
          })}
        </p>
        <div className="rc-act__narrow">
          <RecapTrackChip
            urn={unt.track.urn}
            title={unt.track.title}
            artistName={unt.track.artist_name}
            artworkUrl={unt.track.artwork_url}
            durationMs={unt.track.duration_ms}
            highlight={unt.track.highlight}
            onPreview={onPreview}
          />
        </div>
      </div>
    );
  }

  return null;
});
