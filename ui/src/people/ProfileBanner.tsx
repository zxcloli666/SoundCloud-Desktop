import { memo, useState } from 'react';
import { imageProxyUrl, SafeImg } from '../ui';
import './ProfileBanner.css';

export const ProfileBanner = memo(function ProfileBanner({ url }: { url: string }) {
  const [shownSrc, setShownSrc] = useState<string | null>(null);
  const [failedSrc, setFailedSrc] = useState<string | null>(null);
  const sized = url.replace(/-original\.(\w+)$/i, '-t2480x520.$1');
  const src = imageProxyUrl(sized, 't500x500');

  if (!src || failedSrc === src) return null;

  return (
    <div data-ui="user-banner" className="usr-banner">
      <SafeImg
        src={src}
        alt=""
        draggable={false}
        decoding="async"
        onLoad={() => setShownSrc(src)}
        onError={() => setFailedSrc(src)}
        className={shownSrc === src ? 'usr-banner__img is-shown' : 'usr-banner__img'}
      />
    </div>
  );
});
