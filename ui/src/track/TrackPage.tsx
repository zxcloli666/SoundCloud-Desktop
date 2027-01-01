import { memo, useCallback, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { goBack, navigate, useCanGoBack } from '../router';
import { ArrowLeftIcon, Button, Empty, MusicNoteIcon, RefreshIcon, Skeleton } from '../ui';
import { TrackCommentsSection } from './TrackComments';
import { DeleteTrackModal, EditTrackModal } from './TrackDialogs';
import { TrackHeroSection } from './TrackHeroSection';
import { TrackLinerNotes } from './TrackLinerNotes';
import { TrackLyricsSection } from './TrackLyrics';
import { TrackSimilarSection } from './TrackSimilar';
import { TrackSleeveSection } from './TrackSleeve';
import './TrackPage.css';

const TrackHeroSkeleton = memo(function TrackHeroSkeleton() {
  return (
    <div className="tr-skel">
      <div className="tr-skel__top">
        <Skeleton width={212} height={212} radius={26} />
        <div className="tr-skel__col">
          <Skeleton width={160} height={18} radius={999} />
          <Skeleton width="72%" height={52} radius={16} />
          <Skeleton width={200} height={22} radius={999} />
          <Skeleton width={320} height={44} radius={999} />
        </div>
      </div>
      <Skeleton height={86} radius={14} />
    </div>
  );
});

const TrackStateGate = memo(function TrackStateGate({
  onEdit,
  onDelete,
}: {
  onEdit: () => void;
  onDelete: () => void;
}) {
  const t = useT();
  const gate = useSlice('ui.track_hero', (h) => {
    if (h?.loaded) return 'ok';
    if (h?.error) return `err:${h.offline_copy ? '1' : '0'}:${h.error}`;
    return 'loading';
  });

  if (gate !== 'ok') {
    if (gate.startsWith('err:')) {
      const offlineCopy = gate[4] === '1';
      const error = gate.slice(6);
      return (
        <div data-ui="error-state" className="tr-page__error">
          <Empty
            icon={<MusicNoteIcon size={24} />}
            title={t('libSyncFailed')}
            hint={error}
            actionLabel={t('retry')}
            actionIcon={<RefreshIcon size={14} />}
            onAction={() => void rpc('ui.track_retry', { scope: 'track' }).catch(() => {})}
            secondaryLabel={offlineCopy ? t('openOfflineCopy') : undefined}
            onSecondary={offlineCopy ? () => navigate('/offline') : undefined}
          />
        </div>
      );
    }
    return <TrackHeroSkeleton />;
  }

  return (
    <>
      <ProfileScope id="track-hero">
        <TrackHeroSection onEdit={onEdit} onDelete={onDelete} />
      </ProfileScope>
      <ProfileScope id="track-lyrics">
        <TrackLyricsSection />
      </ProfileScope>
      <ProfileScope id="track-liner">
        <TrackLinerNotes />
      </ProfileScope>
      <ProfileScope id="track-similar">
        <TrackSimilarSection />
      </ProfileScope>
      <div className="tr-grid">
        <ProfileScope id="track-comments">
          <TrackCommentsSection />
        </ProfileScope>
        <ProfileScope id="track-sleeve">
          <TrackSleeveSection />
        </ProfileScope>
      </div>
    </>
  );
});

export const TrackPage = memo(function TrackPage({ urn }: { urn: string }) {
  const t = useT();
  const canBack = useCanGoBack();
  const [editOpen, setEditOpen] = useState(false);
  const [deleteOpen, setDeleteOpen] = useState(false);

  useEffect(() => {
    const wantsLyrics = new URLSearchParams(window.location.search).get('lyrics') === '1';
    void rpc('ui.track_mount', { urn })
      .then(() => {
        if (wantsLyrics) {
          void rpc('ui.track_set_lyrics_open', { open: true, tab: 'lyrics' }).catch(() => {});
        }
      })
      .catch(() => {});
    return () => {
      void rpc('ui.track_mount', { urn: null }).catch(() => {});
    };
  }, [urn]);

  const onEdit = useCallback(() => setEditOpen(true), []);
  const onDelete = useCallback(() => setDeleteOpen(true), []);

  return (
    <section data-ui="page" data-page="track" className="tr-page">
      {canBack && (
        <div className="tr-page__top" data-ui="back">
          <Button variant="ghost" size="sm" icon={<ArrowLeftIcon size={14} />} onClick={goBack}>
            {t('back')}
          </Button>
        </div>
      )}

      <TrackStateGate onEdit={onEdit} onDelete={onDelete} />

      <EditTrackModal open={editOpen} onClose={() => setEditOpen(false)} />
      <DeleteTrackModal open={deleteOpen} onClose={() => setDeleteOpen(false)} />
    </section>
  );
});
