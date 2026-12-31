import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { rpc } from '../../core';
import { useT } from '../../i18n';
import { Button, CloseIcon, IconButton, Modal, PlayIcon, SparklesIcon } from '../../ui';
import { CosmosCanvas } from './CosmosCanvas';
import {
  type CosmosStar,
  closeWaveConstructor,
  DEFAULT_WAVE_DRAFT,
  draftToPreset,
  isDraftDefault,
  normalizePreview,
  starTrackUrn,
  toPatchPayload,
  toPreviewArgs,
  useWaveConstructorOpen,
  type WavePreset,
  type WaveTuningDraft,
} from './types';
import { useWaveSettingsSlice } from './useWaveSlice';
import { WaveConstructorControls } from './WaveConstructorControls';
import { WavePreviewList } from './WavePreviewList';
import './WaveConstructorModal.css';

export const WaveConstructorModal = memo(function WaveConstructorModal() {
  const open = useWaveConstructorOpen();
  if (!open) return null;
  return <WaveConstructorDialog />;
});

const WaveConstructorDialog = memo(function WaveConstructorDialog() {
  const t = useT();
  const initial = useWaveSettingsSlice();

  const [draft, setDraft] = useState<WaveTuningDraft>(() => initial.draft);
  const [presets, setPresets] = useState<WavePreset[]>(() => [...initial.presets]);
  const [stars, setStars] = useState<CosmosStar[]>([]);
  const [picked, setPicked] = useState<CosmosStar[]>([]);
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
      seedCount:
        draft.anchor === 'custom' ? draft.seed_tracks.length + draft.seed_artists.length : 0,
      loading,
    }),
    [
      draft.anchor,
      draft.discovery,
      draft.popularity,
      draft.seed_artists.length,
      draft.seed_tracks.length,
      loading,
    ],
  );

  const defaultState = isDraftDefault(draft);

  return (
    <Modal
      open
      bare
      width={940}
      closeLabel={t('close')}
      onClose={closeWaveConstructor}
      zIndex={120}
    >
      <div className="wc-modal" data-ui="wave-constructor">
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
            <CosmosCanvas stars={stars} tuning={tuning} onPlayStar={onPlayTrack} />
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
    </Modal>
  );
});
