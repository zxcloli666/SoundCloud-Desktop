import { memo, useState } from 'react';
import { imageProxyUrl } from '../ui';
import './ProfileBanner.css';

export const ProfileBanner = memo(function ProfileBanner({ url }: { url: string }) {
  const [state, setState] = useState<'loading' | 'shown' | 'failed'>('loading');
  const sized = url.replace(/-original\.(\w+)$/i, '-t2480x520.$1');
  const src = imageProxyUrl(sized, 't500x500');

  if (!src || state === 'failed') return null;

  return (
    <div data-ui="user-banner" className="usr-banner">
      <img
        src={src}
        alt=""
        draggable={false}
        decoding="async"
        onLoad={() => setState('shown')}
        onError={() => setState('failed')}
        className={state === 'shown' ? 'usr-banner__img is-shown' : 'usr-banner__img'}
      />
    </div>
  );
});
