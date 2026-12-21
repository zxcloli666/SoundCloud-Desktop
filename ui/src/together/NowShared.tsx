import { memo } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import { imageProxyUrl, SafeImg } from '../ui';

export const NowShared = memo(function NowShared() {
  const t = useT();
  const hostName = useSlice('ui.together_track', (s) => s?.host_name ?? '');
  const isHost = useSlice('ui.together_track', (s) => s?.is_host ?? false);
  const status = useSlice('ui.together_track', (s) => s?.status ?? 'idle');
  const title = useSlice('ui.together_track', (s) => s?.title ?? null);
  const artist = useSlice('ui.together_track', (s) => s?.artist ?? null);
  const coverRaw = useSlice('ui.together_track', (s) => s?.cover_raw ?? null);

  const caption = isHost ? t('tgFriendsHear') : t('tgHostPlays', { name: hostName });
  const cover = imageProxyUrl(coverRaw, 't200x200');
  const playing = status === 'playing';

  return (
    <div className="tg-now">
      <div className="tg-now__art">
        <SafeImg src={cover} alt="" decoding="async" />
        {playing && (
          <div data-scheme="dark" className="tg-now__eq" aria-hidden="true">
            <i />
            <i />
            <i />
          </div>
        )}
      </div>
      <div className="tg-now__meta">
        <p className="tg-now__cap">{caption}</p>
        <p className="tg-now__title">{title ?? t('tgNothingYet')}</p>
        {artist && <p className="tg-now__artist">{artist}</p>}
      </div>
    </div>
  );
});
