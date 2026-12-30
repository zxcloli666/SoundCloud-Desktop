import { memo, useCallback, useEffect } from 'react';
import { rpc, useMobileUi, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { DesktopMomentsPage } from './DesktopMomentsPage';
import { MobileMomentsPage } from './MobileMomentsPage';
import './Moments.css';

let pendingStartUrn: string | null = null;

export function setPendingMomentStart(urn: string | null) {
  pendingStartUrn = urn;
}

export const MomentsPage = memo(function MomentsPage() {
  const mobile = useMobileUi();
  const data = useSlice('ui.moments', (v) => v);

  useEffect(() => {
    const startUrn = pendingStartUrn ?? new URLSearchParams(window.location.search).get('start');
    pendingStartUrn = null;
    void rpc('ui.moments_mount', { mounted: true, start_urn: startUrn || undefined }).catch(
      () => {},
    );
    return () => {
      void rpc('ui.moments_mount', { mounted: false }).catch(() => {});
    };
  }, []);

  const onStep = useCallback((delta: -1 | 1) => {
    void rpc('ui.moments_step', { delta }).catch(() => {});
  }, []);

  const onToggle = useCallback(() => {
    void rpc('ui.moments_toggle').catch(() => {});
  }, []);

  const onReload = useCallback(() => {
    void rpc('ui.moments_reload').catch(() => {});
  }, []);

  const View = mobile ? MobileMomentsPage : DesktopMomentsPage;
  return (
    <ProfileScope id="moments-page">
      <View data={data} onStep={onStep} onToggle={onToggle} onReload={onReload} />
    </ProfileScope>
  );
});
