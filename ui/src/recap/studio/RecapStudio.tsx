import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { rpc } from '../../core';
import type { RecapCardAspect, RecapCardTemplate, RecapData } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { Button, CheckIcon, Chip, CopyIcon, DownloadIcon } from '../../ui';
import { archetypeMeta, formatMonthShort, formatTopPct } from '../types';
import { type CardLabels, cardDimensions, renderRecapCard } from './drawCards';
import './RecapStudio.css';

export const RecapStudio = memo(function RecapStudio({
  data,
  template,
  aspect,
  shareText,
  shareCopied,
  shareSaved,
}: {
  data: RecapData;
  template: RecapCardTemplate;
  aspect: RecapCardAspect;
  shareText: string;
  shareCopied: boolean;
  shareSaved: boolean;
}) {
  const t = useT();
  const lang = useLang();
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const [rendering, setRendering] = useState(false);
  const [textCopied, setTextCopied] = useState(false);

  const labels = useMemo<CardLabels>(() => {
    const meta = archetypeMeta(data.archetype.id);
    const twin = data.soundTwin;
    const twinClues: string[] = [];
    if (twin?.clueCity) twinClues.push(t('recapTwinClueCity', { city: twin.clueCity }));
    else if (twin?.clueCountry) {
      twinClues.push(t('recapTwinClueCountry', { country: twin.clueCountry }));
    }
    if (twin && twin.sharedTracksCount > 0) {
      twinClues.push(t('recapTwinClueSharedCount', { count: twin.sharedTracksCount }));
    }
    if (twin?.sharedGenre) twinClues.push(t('recapTwinClueGenre', { genre: twin.sharedGenre }));
    return {
      yearLabel: t('recapYearLabel', { year: data.year }),
      monograph: t('recapActOpeningEyebrow'),
      archetypeTitle: t(meta.title),
      archetypeDesc: t(meta.desc),
      minutes: t('recapShareMinutes'),
      plays: t('recapSharePlays'),
      tracks: t('recapShareTracks'),
      artists: t('recapShareArtists'),
      topArtist: t('recapShareTopArtist'),
      topTrack: t('recapShareTopTrack'),
      dna: t('recapFinaleDna'),
      diversity: t('recapSonicDiversity', { score: data.sonic.diversityScore }),
      soundTwin: t('recapTwinEyebrow'),
      twinAnonName: twin?.kind === 'club' ? t('recapTwinClubName') : t('recapTwinAnonName'),
      twinSharedTitle: t('recapTwinShared'),
      twinGiftsTitle: t('recapTwinGifts'),
      twinClues: twinClues.slice(0, 3),
      matchPct: twin
        ? t('recapTwinMatch', { pct: twin.similarityPct })
        : t('recapActOpeningEyebrow'),
      topPctLabel: (pct) => t('recapTopPctShort', { pct: formatTopPct(pct) }),
      topListenerBadge: (pct) => t('recapTopListenerBadge', { pct: formatTopPct(pct) }),
      erasTitle: t('recapErasEyebrow'),
      galaxyTitle: t('recapGalaxyEyebrow'),
      topFiveTitle: t('recapTopTracks'),
      months: Array.from({ length: 12 }, (_, i) => formatMonthShort(lang, i + 1)),
    };
  }, [data, lang, t]);

  useEffect(() => {
    let alive = true;
    const canvas = canvasRef.current;
    if (!canvas) return;
    setRendering(true);
    void renderRecapCard(canvas, data, template, aspect, labels, () => !alive).finally(() => {
      if (alive) setRendering(false);
    });
    return () => {
      alive = false;
    };
  }, [aspect, data, labels, template]);

  const selectTemplate = (next: RecapCardTemplate) => {
    void rpc('ui.recap_set_studio', { template: next, aspect: null }).catch(() => {});
  };

  const selectAspect = (next: RecapCardAspect) => {
    void rpc('ui.recap_set_studio', { template: null, aspect: next }).catch(() => {});
  };

  const copyPng = useCallback(async () => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    try {
      const blob = await new Promise<Blob | null>((resolve) =>
        canvas.toBlob((b) => resolve(b), 'image/png'),
      );
      if (blob && typeof ClipboardItem !== 'undefined' && navigator.clipboard?.write) {
        await navigator.clipboard.write([new ClipboardItem({ 'image/png': blob })]);
      } else {
        await navigator.clipboard.writeText(shareText);
      }
      void rpc('ui.recap_mark_shared', { copied: true }).catch(() => {});
    } catch {
      await navigator.clipboard.writeText(shareText).catch(() => {});
      void rpc('ui.recap_mark_shared', { copied: true }).catch(() => {});
    }
  }, [shareText]);

  const savePng = useCallback(async () => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const pngBase64 = canvas.toDataURL('image/png');
    const filename = `soundcloud-recap-${data.year}-${template}.png`;
    await rpc('ui.recap_save_png', { filename, pngBase64 }).catch(() => {});
  }, [data.year, template]);

  const copySummaryText = useCallback(async () => {
    await navigator.clipboard.writeText(shareText).catch(() => {});
    setTextCopied(true);
    window.setTimeout(() => setTextCopied(false), 1800);
  }, [shareText]);

  const [cw, ch] = cardDimensions(aspect);
  const templates: Array<{ id: RecapCardTemplate; label: string }> = [
    { id: 'passport', label: t('recapStudioTplPassport') },
    { id: 'topFive', label: t('recapStudioTplTopFive') },
    { id: 'sonicMap', label: t('recapStudioTplSonicMap') },
    { id: 'eraStrip', label: t('recapStudioTplEraStrip') },
    { id: 'soundTwin', label: t('recapStudioTplSoundTwin') },
  ];
  const aspects: Array<{ id: RecapCardAspect; label: string }> = [
    { id: 'story9x16', label: t('recapStudioAspectStory') },
    { id: 'portrait4x5', label: t('recapStudioAspectPortrait') },
    { id: 'wide16x9', label: t('recapStudioAspectWide') },
  ];

  return (
    <div className="rc-studio" data-ui="recap-studio">
      <div className="rc-studio__stage">
        <div
          className={`rc-studio__pedestal rc-studio__pedestal--${aspect}`}
          style={{ aspectRatio: `${cw} / ${ch}` }}
        >
          <canvas ref={canvasRef} className="rc-studio__canvas" />
          {rendering && <div className="rc-studio__busy">{t('recapStudioRendering')}</div>}
        </div>
      </div>

      <aside className="rc-studio__controls">
        <div className="rc-panel">
          <div className="rc-panel__head">
            <span>{t('recapStudioTemplate')}</span>
          </div>
          <div className="rc-studio__list">
            {templates.map((item) => (
              <button
                key={item.id}
                type="button"
                className={template === item.id ? 'rc-studio__tpl is-active' : 'rc-studio__tpl'}
                onClick={() => selectTemplate(item.id)}
              >
                <span>{item.label}</span>
                {template === item.id && <CheckIcon size={13} />}
              </button>
            ))}
          </div>
        </div>

        <div className="rc-panel">
          <div className="rc-panel__head">
            <span>{t('recapStudioAspect')}</span>
          </div>
          <div className="rc-studio__aspects">
            {aspects.map((a) => (
              <Chip
                key={a.id}
                label={a.label}
                active={aspect === a.id}
                onClick={() => selectAspect(a.id)}
              />
            ))}
          </div>
        </div>

        <div className="rc-studio__actions">
          <Button
            variant="primary"
            disabled={rendering}
            icon={shareSaved ? <CheckIcon size={14} /> : <DownloadIcon size={14} />}
            onClick={() => void savePng()}
          >
            {shareSaved ? t('recapStudioSaved') : t('recapStudioSavePng')}
          </Button>
          <Button
            variant="default"
            disabled={rendering}
            icon={shareCopied ? <CheckIcon size={14} /> : <CopyIcon size={14} />}
            onClick={() => void copyPng()}
          >
            {shareCopied ? t('recapStudioCopied') : t('recapStudioCopyImg')}
          </Button>
          <Button
            variant="ghost"
            icon={textCopied ? <CheckIcon size={14} /> : <CopyIcon size={14} />}
            onClick={() => void copySummaryText()}
          >
            {textCopied ? t('recapStudioCopied') : t('recapStudioCopyText')}
          </Button>
        </div>
      </aside>
    </div>
  );
});
