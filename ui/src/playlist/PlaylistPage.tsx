import { memo, useCallback, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { goBack, navigate, useCanGoBack } from '../router';
import { ArrowLeftIcon, Button, Empty, MusicNoteIcon, RefreshIcon } from '../ui';
import {
  DeletePlaylistModal,
  DuplicatesModal,
  EditPlaylistModal,
  SharePlaylistModal,
} from './PlaylistDialogs';
import { PlaylistHeroSection } from './PlaylistHeroSection';
import { PlaylistLedger } from './PlaylistLedger';
import { PlaylistMoreCrates } from './PlaylistMoreCrates';
import { PlaylistSetRibbon } from './PlaylistSetRibbon';
import { PlaylistTrackSection } from './PlaylistTrackSection';
import './PlaylistPage.css';

const PlaylistStateGate = memo(function PlaylistStateGate({
  urn,
  onEdit,
  onDupes,
  onDelete,
  onShare,
}: {
  urn: string;
  onEdit: () => void;
  onDupes: () => void;
  onDelete: () => void;
  onShare: () => void;
}) {
  const t = useT();
  const gate = useSlice('ui.playlist_hero', (h) => {
    if (h?.loaded) return 'ok';
    if (h?.error) return `err:${h.offlineCopy ? '1' : '0'}:${h.error}`;
    return 'loading';
  });

  if (gate !== 'ok') {
    if (gate.startsWith('err:')) {
      const offlineCopy = gate[4] === '1';
      const error = gate.slice(6);
      return (
        <Empty
          icon={<MusicNoteIcon size={24} />}
          title={t('libSyncFailed')}
          hint={error}
          actionLabel={t('retry')}
          actionIcon={<RefreshIcon size={14} />}
          onAction={() => void rpc('ui.playlist_retry', { scope: 'playlist' }).catch(() => {})}
          secondaryLabel={offlineCopy ? t('openOfflineCopy') : undefined}
          onSecondary={
            offlineCopy
              ? () => navigate(`/offline/collection/${encodeURIComponent(`playlist:${urn}`)}`)
              : undefined
          }
        />
      );
    }
    return (
      <div className="pl-page__loading">
        <span className="ui-save-spin" aria-hidden="true" />
      </div>
    );
  }

  return (
    <>
      <ProfileScope id="playlist-hero">
        <PlaylistHeroSection
          onEdit={onEdit}
          onDupes={onDupes}
          onDelete={onDelete}
          onShare={onShare}
        />
      </ProfileScope>
      <ProfileScope id="playlist-ledger">
        <PlaylistLedger />
      </ProfileScope>
      <ProfileScope id="playlist-ribbon">
        <PlaylistSetRibbon />
      </ProfileScope>
      <ProfileScope id="playlist-tracks">
        <PlaylistTrackSection />
      </ProfileScope>
      <ProfileScope id="playlist-more">
        <PlaylistMoreCrates />
      </ProfileScope>
    </>
  );
});

export const PlaylistPage = memo(function PlaylistPage({ urn }: { urn: string }) {
  const t = useT();
  const canBack = useCanGoBack();
  const [editOpen, setEditOpen] = useState(false);
  const [dupesOpen, setDupesOpen] = useState(false);
  const [deleteOpen, setDeleteOpen] = useState(false);
  const [shareOpen, setShareOpen] = useState(false);

  useEffect(() => {
    void rpc('ui.playlist_mount', { urn }).catch(() => {});
    return () => {
      void rpc('ui.playlist_mount', { urn: undefined }).catch(() => {});
    };
  }, [urn]);

  const onEdit = useCallback(() => setEditOpen(true), []);
  const onDupes = useCallback(() => setDupesOpen(true), []);
  const onDelete = useCallback(() => setDeleteOpen(true), []);
  const onShare = useCallback(() => setShareOpen(true), []);

  return (
    <section data-ui="page" data-page="playlist" className="pl-page">
      {canBack && (
        <div className="pl-page__top">
          <Button variant="ghost" size="sm" icon={<ArrowLeftIcon size={14} />} onClick={goBack}>
            {t('back')}
          </Button>
        </div>
      )}

      <PlaylistStateGate
        urn={urn}
        onEdit={onEdit}
        onDupes={onDupes}
        onDelete={onDelete}
        onShare={onShare}
      />

      <EditPlaylistModal open={editOpen} onClose={() => setEditOpen(false)} />
      <DuplicatesModal open={dupesOpen} onClose={() => setDupesOpen(false)} />
      <DeletePlaylistModal open={deleteOpen} onClose={() => setDeleteOpen(false)} />
      <SharePlaylistModal open={shareOpen} onClose={() => setShareOpen(false)} />
    </section>
  );
});
