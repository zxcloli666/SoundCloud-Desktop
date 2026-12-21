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
  const maxHeat = useMemo(
    () => Math.max(1, ...data.rhythm.heatmap_7x24),
    [data.rhythm.heatmap_7x24],
  );

  const pivotMonth = data.sonic.pivot_month?.month ?? null;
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
                if (!era.top_track) return;
                onPreview({
                  urn: era.top_track.urn,
                  title: era.top_track.title,
                  artistName: era.top_track.artist_name,
                  artworkUrl: era.top_track.artwork_url ?? null,
                  startMs: era.top_track.highlight?.start_ms ?? 0,
                  lengthMs: era.top_track.highlight?.length_ms ?? 20_000,
                  durationMs: era.top_track.duration_ms,
                });
              }}
            >
              <div className="rc-era-tile__head">
                <span className="rc-era-tile__month">{formatMonthShort(lang, era.month)}</span>
                <span className="rc-era-tile__mood">{t(moodLabelKey(era.mood_tag))}</span>
              </div>
              <div className="rc-era-tile__artist">
                {era.top_artist_name || era.top_genre || '-'}
              </div>
              {era.top_track && <div className="rc-era-tile__track">{era.top_track.title}</div>}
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
                  if (entry.top_track_urn) {
                    onPreview({
                      urn: entry.top_track_urn,
                      title: entry.top_track_title ?? null,
                      artistName: entry.top_track_artist ?? null,
                      startMs: 0,
                      lengthMs: 20_000,
                    });
                  }
                }}
              />
            );
          })}
        </div>
        {activeDay?.top_track_title && (
          <div className="rc-cal-inspect">
            <span className="rc-cal-inspect__label">
              {formatIsoDateShort(lang, activeDay.date)} · {activeDay.top_track_artist} -{' '}
              {activeDay.top_track_title}
            </span>
            {activeDay.top_track_urn && (
              <button
                type="button"
                className="rc-mini-play"
                onClick={() =>
                  onPreview({
                    urn: activeDay.top_track_urn!,
                    title: activeDay.top_track_title ?? null,
                    artistName: activeDay.top_track_artist ?? null,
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
              {formatWeekdayShort(lang, data.rhythm.peak_weekday)}{' '}
              {String(data.rhythm.peak_hour).padStart(2, '0')}:00
            </span>
          </div>
          <div className="rc-heat-matrix">
            {[0, 1, 2, 3, 4, 5, 6].map((dayIdx) => (
              <div key={dayIdx} className="rc-heat-row">
                <span className="rc-heat-row__day">{formatWeekdayShort(lang, dayIdx)}</span>
                <div className="rc-heat-row__cells">
                  {Array.from({ length: 24 }, (_, hour) => {
                    const count = data.rhythm.heatmap_7x24[dayIdx * 24 + hour] ?? 0;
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
            {data.insights.record_day && (
              <div className="rc-record-item">
                <span>{t('recapRecordDay')}</span>
                <strong>
                  {formatIsoDateShort(lang, data.insights.record_day.date)} ·{' '}
                  {data.insights.record_day.minutes}m
                </strong>
              </div>
            )}
            {data.insights.longest_marathon && (
              <div className="rc-record-item">
                <span>{t('recapMarathon')}</span>
                <strong>
                  {formatDurationMinutes(data.insights.longest_marathon.duration_minutes)} ·{' '}
                  {data.insights.longest_marathon.tracks_count}
                </strong>
              </div>
            )}
            {data.insights.longest_streak && (
              <div className="rc-record-item">
                <span>{t('recapStreak')}</span>
                <strong>{data.insights.longest_streak.days}d</strong>
              </div>
            )}
            {data.insights.binge_day && (
              <div className="rc-record-item">
                <span>{t('recapBinge')}</span>
                <strong>
                  {data.insights.binge_day.plays_in_day}x · {data.insights.binge_day.track.title}
                </strong>
              </div>
            )}
          </div>
        </section>
      </div>
    </div>
  );
});
