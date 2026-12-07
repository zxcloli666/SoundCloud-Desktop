import { memo } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';

export const OfflineRowSubtitle = memo(function OfflineRowSubtitle({
  urn,
  artist,
  artistUrn,
  forging,
}: {
  urn: string;
  artist: string;
  artistUrn: string | null;
  forging: boolean;
}) {
  const t = useT();
  const progress = useSlice(`download:${urn}`, (d) => d?.progress ?? null);

  if (progress !== null) {
    return (
      <div className="off-row__dl-bar">
        <span className="off-row__dl-fill" style={{ transform: `scaleX(${progress})` }} />
      </div>
    );
  }
  if (forging) return <p className="off-row__sub is-forging">{t('offRowForging')}</p>;
  return (
    <p className="off-row__sub">
      {artistUrn ? (
        <button
          type="button"
          onClick={() => navigate(`/user/${encodeURIComponent(artistUrn)}`)}
          className="off-row__artist-btn"
        >
          {artist}
        </button>
      ) : (
        artist
      )}
    </p>
  );
});
