import { memo } from 'react';
import type { RecapData } from '../../../core/gen/rpc';
import { useT } from '../../../i18n';
import { imageProxyUrl, MusicNoteIcon, SafeImg } from '../../../ui';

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
