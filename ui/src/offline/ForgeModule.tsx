import { memo } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import './ForgeModule.css';

const CHEVRONS = Array.from({ length: 16 }, (_, i) => i);
const SPARKS = [
  { left: '8%', dur: '2.1s', delay: '-0.2s', size: 3 },
  { left: '42%', dur: '2.7s', delay: '-1.3s', size: 2 },
  { left: '70%', dur: '2.4s', delay: '-1.9s', size: 3 },
  { left: '24%', dur: '3.1s', delay: '-0.8s', size: 2 },
];

const Belt = memo(function Belt({ active, warm }: { active: boolean; warm: boolean }) {
  return (
    <div className="off-belt" aria-hidden="true">
      <div className={active ? 'off-belt__track off-anim is-active' : 'off-belt__track'}>
        {CHEVRONS.map((i) => (
          <span
            key={i}
            className={['off-belt__chev', active && 'is-active', warm && active && 'is-warm']
              .filter(Boolean)
              .join(' ')}
          />
        ))}
      </div>
    </div>
  );
});

const Station = memo(function Station({
  label,
  value,
  sub,
  hot,
}: {
  label: string;
  value: number;
  sub: string;
  hot?: boolean;
}) {
  const burning = Boolean(hot && value > 0);
  return (
    <div className="off-station">
      {burning && <div className="off-station__bloom off-anim" aria-hidden="true" />}
      {burning && (
        <div className="off-station__sparks" aria-hidden="true">
          {SPARKS.map((s) => (
            <span
              key={s.left}
              className="off-station__spark off-anim"
              style={{
                left: s.left,
                width: s.size,
                height: s.size,
                animation: `off-spark ${s.dur} ease-out ${s.delay} infinite`,
              }}
            />
          ))}
        </div>
      )}
      <div className="off-station__body">
        <div className="off-station__lbl">{label}</div>
        <div className={burning ? 'off-station__val is-hot' : 'off-station__val'}>{value}</div>
        <div className="off-station__sub">{sub}</div>
      </div>
    </div>
  );
});

export const ForgeModule = memo(function ForgeModule() {
  const t = useT();
  const status = useSlice('ui.offline_forge', (f) => f);
  const incoming = status?.incoming ?? 0;
  const transcoding = status?.transcoding ?? 0;
  const clean = status?.clean ?? 0;
  const ffmpeg = status?.ffmpeg ?? 'preparing';
  const forgingTitle = status?.forging_title ?? null;

  const badgeLabel =
    ffmpeg === 'ready'
      ? t('offFfmpegReady')
      : ffmpeg === 'unavailable'
        ? t('offFfmpegUnavailable')
        : t('offFfmpegPreparing');

  const log =
    transcoding > 0 && forgingTitle
      ? t('offForgeLogActive', { title: forgingTitle })
      : incoming > 0 && ffmpeg !== 'ready'
        ? t('offForgeLogWaiting')
        : incoming > 0
          ? t('offForgeLogQueued', { count: incoming })
          : t('offForgeLogIdle');

  return (
    <div className="off-forge">
      <div className="off-forge__top">
        <span className="off-forge__kicker">
          {t('offForgeTitle')}
          <b>· {t('offForgeSub')}</b>
        </span>
        <span className={`off-forge__badge is-${ffmpeg}`}>
          <span
            className={
              ffmpeg === 'preparing' ? 'off-forge__dot off-anim is-pulse' : 'off-forge__dot'
            }
          />
          {badgeLabel}
        </span>
      </div>

      <div className="off-forge__flow">
        <Station label={t('offStRaw')} value={incoming} sub={t('offStRawSub')} />
        <Belt active={incoming > 0 && ffmpeg === 'ready'} warm={false} />
        <Station
          label={t('offStForge')}
          value={transcoding}
          sub={transcoding > 0 ? t('offStForgeSubActive') : t('offStForgeSubIdle')}
          hot
        />
        <Belt active={transcoding > 0} warm />
        <Station label={t('offStClean')} value={clean} sub={t('offStCleanSub')} />
      </div>

      <div className="off-forge__log">
        <span className="off-forge__log-prompt">›</span>
        <span className="off-forge__log-text">{log}</span>
        {transcoding > 0 && <span className="off-forge__cursor off-anim" aria-hidden="true" />}
      </div>
    </div>
  );
});
