import { memo, useCallback, useState } from 'react';
import { rpc } from '../core';
import type { RecapSummary } from '../core/gen/rpc';
import { useLang, useT } from '../i18n';
import { CheckIcon, CopyIcon, DownloadIcon, imageProxyUrl, MusicNoteIcon, SafeImg } from '../ui';
import './RecapShareCard.css';

function renderShareCanvas(
  summary: RecapSummary,
  labels: { minutes: string; plays: string; topArtist: string; topTrack: string },
  lang: string,
): string {
  const canvas = document.createElement('canvas');
  canvas.width = 1080;
  canvas.height = 1350;
  const ctx = canvas.getContext('2d');
  if (!ctx) return '';

  const grad = ctx.createLinearGradient(0, 0, 1080, 1350);
  grad.addColorStop(0, '#12131c');
  grad.addColorStop(0.55, '#1a1526');
  grad.addColorStop(1, '#0d0e14');
  ctx.fillStyle = grad;
  ctx.fillRect(0, 0, 1080, 1350);

  const glow = ctx.createRadialGradient(840, 260, 40, 840, 260, 520);
  glow.addColorStop(0, 'rgba(255, 85, 0, 0.34)');
  glow.addColorStop(1, 'rgba(255, 85, 0, 0)');
  ctx.fillStyle = glow;
  ctx.fillRect(0, 0, 1080, 1350);

  const fmt = new Intl.NumberFormat(lang);
  ctx.fillStyle = 'rgba(255,255,255,0.52)';
  ctx.font = '600 24px ui-monospace, SFMono-Regular, monospace';
  ctx.fillText('SOUNDCLOUD DESKTOP', 84, 120);

  ctx.fillStyle = '#ffffff';
  ctx.font = '900 180px Inter, system-ui, sans-serif';
  ctx.fillText(String(summary.year), 78, 310);

  ctx.fillStyle = 'rgba(255,255,255,0.45)';
  ctx.font = '600 24px ui-monospace, SFMono-Regular, monospace';
  ctx.fillText(labels.minutes.toUpperCase(), 84, 430);
  ctx.fillText(labels.plays.toUpperCase(), 540, 430);

  ctx.fillStyle = '#ffffff';
  ctx.font = '800 72px Inter, system-ui, sans-serif';
  ctx.fillText(fmt.format(summary.minutes), 84, 512);
  ctx.fillText(fmt.format(summary.plays), 540, 512);

  let y = 640;
  if (summary.topArtist) {
    ctx.fillStyle = 'rgba(255,255,255,0.45)';
    ctx.font = '600 22px ui-monospace, SFMono-Regular, monospace';
    ctx.fillText(labels.topArtist.toUpperCase(), 84, y);
    ctx.fillStyle = '#ffffff';
    ctx.font = '800 54px Inter, system-ui, sans-serif';
    ctx.fillText(summary.topArtist.artistName.slice(0, 28), 84, y + 66);
    y += 150;
  }

  if (summary.topTracks.length > 0) {
    ctx.fillStyle = 'rgba(255,255,255,0.45)';
    ctx.font = '600 22px ui-monospace, SFMono-Regular, monospace';
    ctx.fillText(labels.topTrack.toUpperCase(), 84, y);
    y += 58;
    for (let i = 0; i < Math.min(3, summary.topTracks.length); i += 1) {
      const tr = summary.topTracks[i];
      if (!tr) continue;
      ctx.fillStyle = '#ff5500';
      ctx.font = '800 34px Inter, system-ui, sans-serif';
      ctx.fillText(`${i + 1}`, 84, y);
      ctx.fillStyle = '#ffffff';
      ctx.font = '700 34px Inter, system-ui, sans-serif';
      ctx.fillText(tr.title.slice(0, 34), 136, y);
      ctx.fillStyle = 'rgba(255,255,255,0.52)';
      ctx.font = '500 26px Inter, system-ui, sans-serif';
      ctx.fillText(tr.artistName.slice(0, 36), 136, y + 36);
      y += 96;
    }
  }

  ctx.fillStyle = 'rgba(255,255,255,0.35)';
  ctx.font = '600 22px ui-monospace, SFMono-Regular, monospace';
  ctx.fillText('scnative.dev', 84, 1264);

  return canvas.toDataURL('image/png');
}

export const RecapShareCard = memo(function RecapShareCard({
  summary,
  shareText,
  copied,
}: {
  summary: RecapSummary;
  shareText: string;
  copied: boolean;
}) {
  const t = useT();
  const lang = useLang();
  const [saved, setSaved] = useState(false);
  const fmt = new Intl.NumberFormat(lang);
  const topArtist = summary.topArtist;
  const cover = imageProxyUrl(
    topArtist?.artworkUrl ?? summary.topTracks[0]?.artworkUrl,
    't300x300',
  );

  const onCopy = useCallback(() => {
    void navigator.clipboard?.writeText(shareText).catch(() => {});
    void rpc('ui.recap_mark_shared', { copied: true }).catch(() => {});
  }, [shareText]);

  const onSave = useCallback(() => {
    const url = renderShareCanvas(
      summary,
      {
        minutes: t('recapShareMinutes'),
        plays: t('recapSharePlays'),
        topArtist: t('recapShareTopArtist'),
        topTrack: t('recapShareTopTrack'),
      },
      lang,
    );
    if (!url) return;
    const a = document.createElement('a');
    a.href = url;
    a.download = `soundcloud-recap-${summary.year}.png`;
    a.click();
    setSaved(true);
  }, [lang, summary, t]);

  return (
    <div className="rc-frame">
      <div className="rc-eyebrow">{t('recapShareTitle')}</div>
      <div className="rc-share-card" data-scheme="dark">
        <div className="rc-share-card__top">
          <div>
            <span className="rc-share-card__brand">SOUNDCLOUD DESKTOP</span>
            <div className="rc-share-card__year">{summary.year}</div>
          </div>
          <div className="rc-share-card__art">
            <SafeImg src={cover} alt="" draggable={false} fallback={<MusicNoteIcon size={28} />} />
          </div>
        </div>

        <div className="rc-share-stats">
          <div className="rc-share-stat">
            <span className="rc-share-stat__val">{fmt.format(summary.minutes)}</span>
            <span className="rc-share-stat__lbl">{t('recapShareMinutes')}</span>
          </div>
          <div className="rc-share-stat">
            <span className="rc-share-stat__val">{fmt.format(summary.plays)}</span>
            <span className="rc-share-stat__lbl">{t('recapSharePlays')}</span>
          </div>
          <div className="rc-share-stat">
            <span className="rc-share-stat__val">{fmt.format(summary.artistsCount)}</span>
            <span className="rc-share-stat__lbl">{t('recapShareArtists')}</span>
          </div>
        </div>

        {topArtist && (
          <div className="rc-share-block">
            <span className="rc-share-block__lbl">{t('recapShareTopArtist')}</span>
            <span className="rc-share-block__val">{topArtist.artistName}</span>
          </div>
        )}

        {summary.topTracks.length > 0 && (
          <ol className="rc-share-tracks">
            {summary.topTracks.slice(0, 3).map((tr, i) => (
              <li key={tr.trackUrn} className="rc-share-track">
                <span className="rc-share-track__num">{i + 1}</span>
                <span className="rc-share-track__title">{tr.title}</span>
                <span className="rc-share-track__artist">{tr.artistName}</span>
              </li>
            ))}
          </ol>
        )}
      </div>

      <div className="rc-share-actions">
        <button type="button" className="rc-share-btn is-primary" onClick={onCopy}>
          {copied ? <CheckIcon size={14} /> : <CopyIcon size={14} />}
          <span>{copied ? t('recapShareCopied') : t('recapShareCopy')}</span>
        </button>
        <button type="button" className="rc-share-btn" onClick={onSave}>
          {saved ? <CheckIcon size={14} /> : <DownloadIcon size={14} />}
          <span>{saved ? t('recapShareSaved') : t('recapShareSave')}</span>
        </button>
      </div>
    </div>
  );
});
