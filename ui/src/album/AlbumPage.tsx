import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { goBack, navigate, useCanGoBack } from '../router';
import { ArrowLeftIcon, Button, DiscIcon, Empty, RefreshIcon } from '../ui';
import { AlbumCastSection } from './AlbumCastSection';
import { AlbumHeroSection } from './AlbumHeroSection';
import { AlbumTrackSection } from './AlbumTrackSection';
import './AlbumPage.css';

const AlbumStateGate = memo(function AlbumStateGate({ id }: { id: string }) {
  const t = useT();
  const gate = useSlice('ui.album_hero', (h) => {
    if (h?.loaded) return 'ok';
    if (h?.error) return `err:${h.offline_copy ? '1' : '0'}:${h.error}`;
    return 'loading';
  });

  if (gate !== 'ok') {
    if (gate.startsWith('err:')) {
      const offlineCopy = gate[4] === '1';
      const error = gate.slice(6);
      return (
        <Empty
          icon={<DiscIcon size={24} />}
          title={t('libSyncFailed')}
          hint={error}
          actionLabel={t('retry')}
          actionIcon={<RefreshIcon size={14} />}
          onAction={() => void rpc('ui.album_retry').catch(() => {})}
          secondaryLabel={offlineCopy ? t('openOfflineCopy') : undefined}
          onSecondary={
            offlineCopy
              ? () => navigate(`/offline/collection/${encodeURIComponent(`album:${id}`)}`)
              : undefined
          }
        />
      );
    }
    return (
      <div className="alb-page__loading">
        <span className="ui-save-spin" aria-hidden="true" />
      </div>
    );
  }

  return (
    <>
      <ProfileScope id="album-hero">
        <AlbumHeroSection />
      </ProfileScope>
      <ProfileScope id="album-cast">
        <AlbumCastSection />
      </ProfileScope>
      <ProfileScope id="album-tracks">
        <AlbumTrackSection />
      </ProfileScope>
    </>
  );
});

export const AlbumPage = memo(function AlbumPage({ id }: { id: string }) {
  const t = useT();
  const canBack = useCanGoBack();

  useEffect(() => {
    void rpc('ui.album_mount', { id }).catch(() => {});
    return () => {
      void rpc('ui.album_mount', { id: undefined }).catch(() => {});
    };
  }, [id]);

  return (
    <section data-ui="page" data-page="album" className="alb-page">
      {canBack && (
        <div className="alb-page__top" data-ui="back">
          <Button variant="ghost" size="sm" icon={<ArrowLeftIcon size={14} />} onClick={goBack}>
            {t('back')}
          </Button>
        </div>
      )}
      <AlbumStateGate id={id} />
    </section>
  );
});
