import { memo, useMemo, useState } from 'react';
import type { RecapCalendarDay, RecapData } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { PlayIcon } from '../../ui';
import {
  formatDurationMinutes,
  formatIsoDateShort,
  formatMonthShort,
  formatWeekdayShort,
  moodLabelKey,
} from '../types';
import type { PreviewTarget } from '../useRecapAudio';

function buildYearDates(year: number): string[] {
  const out: string[] = [];
  const start = Date.UTC(year, 0, 1);
  const end = Date.UTC(year + 1, 0, 1);
  for (let ts = start; ts < end; ts += 86_400_000) {
    out.push(new Date(ts).toISOString().slice(0, 10));
  }
  return out;
}

export const RecapTimelineTab = memo(function RecapTimelineTab({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const lang = useLang();
  const [selected, setSelected] = useState<{ year: number; day: RecapCalendarDay } | null>(null);
  const selectedDay = selected?.year === data.year ? selected.day : null;
  const setSelectedDay = (day: RecapCalendarDay) => setSelected({ year: data.year, day });

  const calMap = useMemo(() => {
    const m = new Map<string, RecapCalendarDay>();
    for (const d of data.calendar) m.set(d.date, d);
    return m;
  }, [data.calendar]);

  const yearDates = useMemo(() => buildYearDates(data.year), [data.year]);
  const maxDayPlays = useMemo(
    () => Math.max(1, ...data.calendar.map((d) => d.plays)),
    [data.calendar],
  );
  const maxHeat = useMemo(() => Math.max(1, ...data.rhythm.heatmap7x24), [data.rhythm.heatmap7x24]);

  const pivotMonth = data.sonic.pivotMonth?.month ?? null;
  const activeDay = selectedDay ?? data.calendar[data.calendar.length - 1] ?? null;

  return (
    <div className="rc-timeline" data-ui="recap-timeline-tab">
      <section className="rc-panel">
        <div className="rc-panel__head">
          <span>{t('recapErasEyebrow')}</span>
          <span className="rc-mono-num">{data.eras.length} / 12</span>
        </div>
        <div className="rc-eras-grid rc-eras-grid--explorer">
          {data.eras.map((era) => (
            <button
              key={era.month}
              type="button"
              className={pivotMonth === era.month ? 'rc-era-tile is-pivot' : 'rc-era-tile'}
              onClick={() => {
                if (!era.topTrack) return;
                onPreview({
                  urn: era.topTrack.urn,
                  title: era.topTrack.title,
                  artistName: era.topTrack.artistName,
                  artworkUrl: era.topTrack.artworkUrl ?? null,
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
          ))}
        </div>
      </section>

      <section className="rc-panel">
        <div className="rc-panel__head">
          <span>{t('recapCalendarTitle')}</span>
          {activeDay && (
            <span className="rc-mono-num">
              {t('recapCalendarDayTip', {
                date: formatIsoDateShort(lang, activeDay.date),
                plays: activeDay.plays,
                minutes: activeDay.minutes,
              })}
            </span>
          )}
        </div>
        <div className="rc-cal-grid">
          {yearDates.map((iso) => {
            const entry = calMap.get(iso);
            const lvl = entry ? Math.min(4, Math.ceil((entry.plays / maxDayPlays) * 4)) : 0;
            const isSel = activeDay?.date === iso;
            return (
              <button
                key={iso}
                type="button"
                className={isSel ? `rc-cal-cell lvl-${lvl} is-selected` : `rc-cal-cell lvl-${lvl}`}
                title={
                  entry
                    ? t('recapCalendarDayTip', {
                        date: iso,
                        plays: entry.plays,
                        minutes: entry.minutes,
                      })
                    : t('recapCalendarEmpty', { date: iso })
                }
                onMouseEnter={() => entry && setSelectedDay(entry)}
                onClick={() => {
                  if (!entry) return;
                  setSelectedDay(entry);
                  if (entry.topTrackUrn) {
                    onPreview({
                      urn: entry.topTrackUrn,
                      title: entry.topTrackTitle ?? null,
                      artistName: entry.topTrackArtist ?? null,
                      startMs: 0,
                      lengthMs: 20_000,
                    });
                  }
                }}
              />
            );
          })}
        </div>
        {activeDay?.topTrackTitle && (
          <div className="rc-cal-inspect">
            <span className="rc-cal-inspect__label">
              {formatIsoDateShort(lang, activeDay.date)} · {activeDay.topTrackArtist} -{' '}
              {activeDay.topTrackTitle}
            </span>
            {activeDay.topTrackUrn && (
              <button
                type="button"
                className="rc-mini-play"
                onClick={() =>
                  onPreview({
                    urn: activeDay.topTrackUrn!,
                    title: activeDay.topTrackTitle ?? null,
                    artistName: activeDay.topTrackArtist ?? null,
                    startMs: 0,
                    lengthMs: 20_000,
                  })
                }
              >
                <PlayIcon size={12} />
                <span>{t('recapPreview')}</span>
              </button>
            )}
          </div>
        )}
      </section>

      <div className="rc-timeline-split">
        <section className="rc-panel">
          <div className="rc-panel__head">
            <span>{t('recapHeatmapTitle')}</span>
            <span className="rc-mono-num">
              {formatWeekdayShort(lang, data.rhythm.peakWeekday)}{' '}
              {String(data.rhythm.peakHour).padStart(2, '0')}:00
            </span>
          </div>
          <div className="rc-heat-matrix">
            {[0, 1, 2, 3, 4, 5, 6].map((dayIdx) => (
              <div key={dayIdx} className="rc-heat-row">
                <span className="rc-heat-row__day">{formatWeekdayShort(lang, dayIdx)}</span>
                <div className="rc-heat-row__cells">
                  {Array.from({ length: 24 }, (_, hour) => {
                    const count = data.rhythm.heatmap7x24[dayIdx * 24 + hour] ?? 0;
                    const alpha = count > 0 ? 0.14 + (count / maxHeat) * 0.86 : 0.04;
                    return (
                      <span
                        key={hour}
                        className="rc-heat-cell"
                        style={{ opacity: alpha }}
                        title={`${formatWeekdayShort(lang, dayIdx)} ${String(hour).padStart(2, '0')}:00: ${count}`}
                      />
                    );
                  })}
                </div>
              </div>
            ))}
          </div>
        </section>

        <section className="rc-panel">
          <div className="rc-panel__head">
            <span>{t('recapRhythmEyebrow')}</span>
          </div>
          <div className="rc-records-list">
            {data.insights.recordDay && (
              <div className="rc-record-item">
                <span>{t('recapRecordDay')}</span>
                <strong>
                  {formatIsoDateShort(lang, data.insights.recordDay.date)} ·{' '}
                  {data.insights.recordDay.minutes}m
                </strong>
              </div>
            )}
            {data.insights.longestMarathon && (
              <div className="rc-record-item">
                <span>{t('recapMarathon')}</span>
                <strong>
                  {formatDurationMinutes(data.insights.longestMarathon.durationMinutes)} ·{' '}
                  {data.insights.longestMarathon.tracksCount}
                </strong>
              </div>
            )}
            {data.insights.longestStreak && (
              <div className="rc-record-item">
                <span>{t('recapStreak')}</span>
                <strong>{data.insights.longestStreak.days}d</strong>
              </div>
            )}
            {data.insights.bingeDay && (
              <div className="rc-record-item">
                <span>{t('recapBinge')}</span>
                <strong>
                  {data.insights.bingeDay.playsInDay}x · {data.insights.bingeDay.track.title}
                </strong>
              </div>
            )}
          </div>
        </section>
      </div>
    </div>
  );
});
