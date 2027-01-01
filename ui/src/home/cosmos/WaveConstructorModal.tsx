import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { rpc, useMobileUi } from '../../core';
import { useT } from '../../i18n';
import {
  Button,
  CloseIcon,
  IconButton,
  MobileSheet,
  Modal,
  PlayIcon,
  SparklesIcon,
} from '../../ui';
import { CosmosCanvas } from './CosmosCanvas';
import {
  addAvoidTrack,
  addSeedTrack,
  type CosmosAnchor,
  type CosmosCluster,
  type CosmosStar,
  closeWaveConstructor,
  DEFAULT_WAVE_DRAFT,
  draftToPreset,
  isDraftDefault,
  MAX_WAVE_SEEDS,
  normalizePreview,
  starTrackUrn,
  toPatchPayload,
  toPreviewArgs,
  useWaveConstructorOpen,
  type VibeStatus,
  type WavePreset,
  type WaveTuningDraft,
} from './types';
import { useWaveSettingsSlice } from './useWaveSlice';
import { WaveConstructorControls } from './WaveConstructorControls';
import { WavePreviewList } from './WavePreviewList';
import './WaveConstructorModal.css';

export const WaveConstructorModal = memo(function WaveConstructorModal() {
  const open = useWaveConstructorOpen();
  const mobile = useMobileUi();
  if (!mobile) {
    if (!open) return null;
    return <WaveConstructorDialog />;
  }
  return <WaveConstructorSheet open={open} />;
});

const WaveConstructorSheet = memo(function WaveConstructorSheet({ open }: { open: boolean }) {
  const t = useT();
  return (
    <MobileSheet
      open={open}
      onClose={closeWaveConstructor}
      panelClassName="wc-sheet-panel"
      role="dialog"
      ariaLabel={t('waveTuneBtn')}
      zIndex={150}
      expandedGap={20}
      dragSelector=".msheet__grab, [data-sheet-drag], .wc-head"
    >
      <WaveConstructorDialog sheet />
    </MobileSheet>
  );
});

const WaveConstructorDialog = memo(function WaveConstructorDialog({
  sheet = false,
}: {
  sheet?: boolean;
}) {
  const t = useT();
  const initial = useWaveSettingsSlice();

  const [draft, setDraft] = useState<WaveTuningDraft>(() => initial.draft);
  const [presets, setPresets] = useState<WavePreset[]>(() => [...initial.presets]);
  const [stars, setStars] = useState<CosmosStar[]>([]);
  const [picked, setPicked] = useState<CosmosStar[]>([]);
  const [clusters, setClusters] = useState<CosmosCluster[]>([]);
  const [avoidAnchors, setAvoidAnchors] = useState<CosmosAnchor[]>([]);
  const [vibeStatus, setVibeStatus] = useState<VibeStatus>('idle');
  const [loading, setLoading] = useState(true);
  const [failed, setFailed] = useState(false);
  const [applying, setApplying] = useState(false);
  const reqIdRef = useRef(0);

  useEffect(() => {
    const reqId = ++reqIdRef.current;
    setLoading(true);
    const timer = window.setTimeout(() => {
      void rpc('player.wave_preview', toPreviewArgs(draft)).then(
        (res) => {
          if (reqIdRef.current !== reqId) return;
          const next = normalizePreview(res);
          setStars(next.stars);
          setPicked(next.picked);
          setClusters(next.clusters);
          setAvoidAnchors(next.avoidAnchors);
          setVibeStatus(next.vibeStatus);
          setFailed(false);
          setLoading(false);
        },
        () => {
          if (reqIdRef.current !== reqId) return;
          setFailed(true);
          setLoading(false);
        },
      );
    }, 280);
    return () => window.clearTimeout(timer);
  }, [draft]);

  const onPlayTrack = useCallback((star: CosmosStar) => {
    if (!star.id) return;
    void rpc('library.play', { key: { list: 'track', urn: starTrackUrn(star) } }).catch(() => {});
  }, []);

  const onSeedStar = useCallback((star: CosmosStar) => {
    setDraft((prev) => addSeedTrack(prev, star));
  }, []);

  const onAvoidStar = useCallback((star: CosmosStar) => {
    setDraft((prev) => addAvoidTrack(prev, star));
  }, []);

  const onToggleCluster = useCallback((clusterId: number) => {
    setDraft((prev) => ({
      ...prev,
      cluster: prev.cluster === clusterId ? null : clusterId,
      active_preset: null,
    }));
  }, []);

  const canSeedStar = useCallback(
    (star: CosmosStar) => {
      if (!star.id) return false;
      if (draft.seed_tracks.some((s) => s.id === star.id)) return draft.anchor !== 'custom';
      return draft.seed_tracks.length + draft.seed_artists.length < MAX_WAVE_SEEDS;
    },
    [draft.anchor, draft.seed_artists.length, draft.seed_tracks],
  );

  const canAvoidStar = useCallback(
    (star: CosmosStar) => {
      if (!star.id) return false;
      if (draft.avoid_tracks.some((s) => s.id === star.id)) return false;
      return draft.avoid_tracks.length + draft.avoid_artists.length < MAX_WAVE_SEEDS;
    },
    [draft.avoid_artists.length, draft.avoid_tracks],
  );

  const onSavePreset = useCallback(
    (name: string) => {
      const id = `custom_${Date.now().toString(36)}`;
      const created = draftToPreset(id, name, draft);
      const nextPresets = [...presets, created];
      setPresets(nextPresets);
      setDraft((prev) => ({ ...prev, active_preset: id }));
      void rpc('settings.patch', { soundwave_presets: nextPresets }).catch(() => {});
    },
    [draft, presets],
  );

  const onDeletePreset = useCallback(
    (id: string) => {
      const nextPresets = presets.filter((p) => p.id !== id);
      setPresets(nextPresets);
      setDraft((prev) => (prev.active_preset === id ? { ...prev, active_preset: null } : prev));
      void rpc('settings.patch', { soundwave_presets: nextPresets }).catch(() => {});
    },
    [presets],
  );

  const onReset = useCallback(() => {
    setDraft({ ...DEFAULT_WAVE_DRAFT });
  }, []);

  const onStartWave = useCallback(async () => {
    setApplying(true);
    try {
      await rpc('settings.patch', toPatchPayload(draft, presets));
      await rpc('library.home_station', { station: 'wave' }).catch(() => {});
      await rpc('ui.home_refresh_station', { station: 'wave' }).catch(() => {});
      await rpc('ui.home_play_wave').catch(() => {});
      closeWaveConstructor();
    } finally {
      setApplying(false);
    }
  }, [draft, presets]);

  const tuning = useMemo(
    () => ({
      discovery: draft.discovery,
      popularity: draft.popularity,
      energy: draft.energy,
      mood: draft.mood,
      focus: draft.focus,
      seedCount:
        draft.anchor === 'custom' ? draft.seed_tracks.length + draft.seed_artists.length : 0,
      loading,
    }),
    [
      draft.anchor,
      draft.discovery,
      draft.energy,
      draft.focus,
      draft.mood,
      draft.popularity,
      draft.seed_artists.length,
      draft.seed_tracks.length,
      loading,
    ],
  );

  const defaultState = isDraftDefault(draft);

  const panel = (
    <div className={sheet ? 'wc-modal wc-sheet' : 'wc-modal'} data-ui="wave-constructor">
      <header className="wc-head">
        <div className="wc-head__title-wrap">
          <span className="wc-head__icon" aria-hidden="true">
            <SparklesIcon size={16} />
          </span>
          <div>
            <h2 className="wc-head__title">{t('waveCosmosTitle')}</h2>
            <p className="wc-head__sub">{t('waveCosmosSub')}</p>
          </div>
        </div>
        <IconButton
          variant="ghost"
          size="sm"
          aria-label={t('close')}
          icon={<CloseIcon size={12} />}
          onClick={closeWaveConstructor}
        />
      </header>

      <div className="wc-body">
        <div className="wc-stage">
          <CosmosCanvas
            stars={stars}
            clusters={clusters}
            avoidAnchors={avoidAnchors}
            selectedCluster={draft.cluster}
            tuning={tuning}
            canSeedStar={canSeedStar}
            canAvoidStar={canAvoidStar}
            onPlayStar={onPlayTrack}
            onSeedStar={onSeedStar}
            onAvoidStar={onAvoidStar}
            onToggleCluster={onToggleCluster}
          />
          <WavePreviewList
            picked={picked}
            loading={loading}
            failed={failed}
            onPlayTrack={onPlayTrack}
          />
        </div>

        <WaveConstructorControls
          draft={draft}
          customPresets={presets}
          vibeStatus={vibeStatus}
          onChange={setDraft}
          onSavePreset={onSavePreset}
          onDeletePreset={onDeletePreset}
        />
      </div>

      <footer className="wc-foot">
        <Button variant="ghost" size="md" disabled={defaultState || applying} onClick={onReset}>
          {t('waveReset')}
        </Button>
        <Button
          variant="primary"
          size="md"
          pill
          disabled={applying}
          icon={<PlayIcon size={12} />}
          onClick={() => void onStartWave()}
        >
          {t('waveStart')}
        </Button>
      </footer>
    </div>
  );

  if (sheet) return panel;

  return (
    <Modal
      open
      bare
      width={940}
      closeLabel={t('close')}
      onClose={closeWaveConstructor}
      zIndex={120}
    >
      {panel}
    </Modal>
  );
});
