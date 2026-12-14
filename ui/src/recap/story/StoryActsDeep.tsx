import { memo } from 'react';
import type { RecapData } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import {
  CrownIcon,
  formatCount,
  HeartIcon,
  Meter,
  PlayIcon,
  ShieldIcon,
  SparklesIcon,
  ZapIcon,
} from '../../ui';
import { CLUSTER_HEX } from '../palettes';
import { RecapTrackChip } from '../RecapTrackChip';
import { axisLabelKey, clusterLabelKey, formatMsClock } from '../types';
import type { PreviewTarget } from '../useRecapAudio';

export const ActObsessions = memo(function ActObsessions({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const { insights } = data;

  return (
    <div className="rc-act rc-act--obsessions">
      <div className="rc-eyebrow">{t('recapObsessionsEyebrow')}</div>
      <div className="rc-cards-2x2">
        {insights.secretObsession && (
          <div className="rc-glass-card">
            <div className="rc-glass-card__head">
              <SparklesIcon size={15} />
              <span>{t('recapObsessionSecret')}</span>
            </div>
            <p className="rc-glass-card__sub">
              {t('recapObsessionSecretSub', { plays: insights.secretObsession.plays })}
            </p>
            <RecapTrackChip
              urn={insights.secretObsession.track.urn}
              title={insights.secretObsession.track.title}
              artistName={insights.secretObsession.track.artistName}
              artworkUrl={insights.secretObsession.track.artworkUrl}
              durationMs={insights.secretObsession.track.durationMs}
              highlight={insights.secretObsession.track.highlight}
              onPreview={onPreview}
              compact
            />
          </div>
        )}
        {insights.untouchableTrack && (
          <div className="rc-glass-card">
            <div className="rc-glass-card__head">
              <ShieldIcon size={15} />
              <span>{t('recapObsessionUntouchable')}</span>
            </div>
            <p className="rc-glass-card__sub">
              {t('recapObsessionUntouchableSub', {
                plays: insights.untouchableTrack.plays,
                pct: insights.untouchableTrack.avgCompletionPct,
              })}
            </p>
            <RecapTrackChip
              urn={insights.untouchableTrack.track.urn}
              title={insights.untouchableTrack.track.title}
              artistName={insights.untouchableTrack.track.artistName}
              artworkUrl={insights.untouchableTrack.track.artworkUrl}
              durationMs={insights.untouchableTrack.track.durationMs}
              highlight={insights.untouchableTrack.track.highlight}
              onPreview={onPreview}
              compact
            />
          </div>
        )}
        {insights.loveAtFirstPlay && (
          <div className="rc-glass-card">
            <div className="rc-glass-card__head">
              <HeartIcon size={15} />
              <span>{t('recapObsessionLove')}</span>
            </div>
            <p className="rc-glass-card__sub">
              {t('recapObsessionLoveSec', { sec: insights.loveAtFirstPlay.secondsToLike })}
            </p>
            <RecapTrackChip
              urn={insights.loveAtFirstPlay.track.urn}
              title={insights.loveAtFirstPlay.track.title}
              artistName={insights.loveAtFirstPlay.track.artistName}
              artworkUrl={insights.loveAtFirstPlay.track.artworkUrl}
              durationMs={insights.loveAtFirstPlay.track.durationMs}
              highlight={insights.loveAtFirstPlay.track.highlight}
              onPreview={onPreview}
              compact
            />
          </div>
        )}
        {insights.skipReflex && (
          <div className="rc-glass-card">
            <div className="rc-glass-card__head">
              <ZapIcon size={15} />
              <span>{t('recapObsessionSkip')}</span>
            </div>
            <p className="rc-glass-card__sub">
              {t('recapObsessionSkipSub', {
                count: formatCount(insights.skipReflex.totalSkips),
                sec: insights.skipReflex.medianSkipSec,
                pct: insights.skipReflex.skipRatePct,
              })}
            </p>
            {insights.skipReflex.mostSkippedTrack && (
              <RecapTrackChip
                urn={insights.skipReflex.mostSkippedTrack.urn}
                title={insights.skipReflex.mostSkippedTrack.title}
                artistName={insights.skipReflex.mostSkippedTrack.artistName}
                artworkUrl={insights.skipReflex.mostSkippedTrack.artworkUrl}
                durationMs={insights.skipReflex.mostSkippedTrack.durationMs}
                highlight={insights.skipReflex.mostSkippedTrack.highlight}
                onPreview={onPreview}
                compact
              />
            )}
          </div>
        )}
      </div>
    </div>
  );
});

export const ActDropTrap = memo(function ActDropTrap({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const trap = data.insights.dropTrap;
  if (!trap) return null;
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
});

export const ActDesktopCrown = memo(function ActDesktopCrown({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const crown = data.insights.desktopCrown;
  if (!crown) return null;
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
});

export const ActSonicDna = memo(function ActSonicDna({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const { sonic } = data;

  return (
    <div className="rc-act rc-act--sonic-dna">
      <div className="rc-eyebrow">{t('recapSonicDnaEyebrow')}</div>
      <div className="rc-pill-row">
        <span className="rc-pill is-accent">
          {t('recapSonicDiversity', { score: sonic.diversityScore })}
        </span>
        {sonic.mertCoverageCount > 0 && (
          <span className="rc-pill">
            {t('recapSonicMertTracks', { count: sonic.mertCoverageCount })}
          </span>
        )}
      </div>
      <div className="rc-axes">
        {sonic.axes.map((axis) => (
          <div key={axis.id} className="rc-axis-row">
            <div className="rc-axis-row__head">
              <span>{t(axisLabelKey(axis.id))}</span>
              <span className="rc-mono-num">{axis.value}</span>
            </div>
            <Meter value={axis.value / 100} size="sm" />
          </div>
        ))}
      </div>
      {sonic.opposites && (
        <div className="rc-opposites">
          <div className="rc-opposites__head">
            <span>{t('recapSonicOpposites')}</span>
            <span className="rc-mono-num">
              {t('recapSonicDistance', { pct: sonic.opposites.distancePct })}
            </span>
          </div>
          <div className="rc-opposites__pair">
            <RecapTrackChip
              urn={sonic.opposites.trackA.urn}
              title={sonic.opposites.trackA.title}
              artistName={sonic.opposites.trackA.artistName}
              artworkUrl={sonic.opposites.trackA.artworkUrl}
              durationMs={sonic.opposites.trackA.durationMs}
              highlight={sonic.opposites.trackA.highlight}
              onPreview={onPreview}
              compact
            />
            <RecapTrackChip
              urn={sonic.opposites.trackB.urn}
              title={sonic.opposites.trackB.title}
              artistName={sonic.opposites.trackB.artistName}
              artworkUrl={sonic.opposites.trackB.artworkUrl}
              durationMs={sonic.opposites.trackB.durationMs}
              highlight={sonic.opposites.trackB.highlight}
              onPreview={onPreview}
              compact
            />
          </div>
        </div>
      )}
    </div>
  );
});

export const ActSonicGalaxy = memo(function ActSonicGalaxy({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const { galaxy, clusters } = data.sonic;

  return (
    <div className="rc-act rc-act--galaxy-story">
      <div className="rc-eyebrow">{t('recapGalaxyEyebrow')}</div>
      <div className="rc-mini-galaxy" onClick={(e) => e.stopPropagation()}>
        <svg viewBox="-1.15 -1.15 2.3 2.3" className="rc-mini-galaxy__svg">
          <circle cx="0" cy="0" r="1" className="rc-mini-galaxy__ring" />
          <circle cx="0" cy="0" r="0.55" className="rc-mini-galaxy__ring" />
          <line x1="-1.05" y1="0" x2="1.05" y2="0" className="rc-mini-galaxy__axis" />
          <line x1="0" y1="-1.05" x2="0" y2="1.05" className="rc-mini-galaxy__axis" />
          {galaxy.map((pt) => {
            const color = CLUSTER_HEX[pt.clusterId % CLUSTER_HEX.length];
            const r = 0.028 + Math.min(0.052, Math.sqrt(pt.plays) * 0.008);
            return (
              <circle
                key={pt.urn}
                cx={pt.x}
                cy={-pt.y}
                r={r}
                fill={color}
                fillOpacity={0.86}
                className="rc-mini-galaxy__dot"
                onClick={() =>
                  onPreview({
                    urn: pt.urn,
                    startMs: pt.highlight?.startMs ?? 0,
                    lengthMs: pt.highlight?.lengthMs ?? 20_000,
                  })
                }
              >
                <title>{`${pt.title} - ${pt.artistName} (${pt.plays})`}</title>
              </circle>
            );
          })}
        </svg>
      </div>
      {clusters.length > 0 && (
        <div className="rc-pill-row">
          {clusters.map((c) => (
            <span key={c.id} className="rc-pill">
              <span
                className="rc-dot-swatch"
                style={{ background: c.colorHex || CLUSTER_HEX[c.id % CLUSTER_HEX.length] }}
              />
              {c.topGenre || t(clusterLabelKey(c.id))} · {c.sharePct}%
            </span>
          ))}
        </div>
      )}
    </div>
  );
});
