import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import {
  Button,
  CheckIcon,
  CloseIcon,
  CopyIcon,
  DownloadIcon,
  IconButton,
  imageProxyUrl,
  Modal,
  SparklesIcon,
} from '../ui';
import { type QuoteCardStyle, renderQuoteCard } from './quoteCardRender';
import './QuoteCardModal.css';

const STYLES: ReadonlyArray<{
  id: QuoteCardStyle;
  labelKey:
    | 'lyQuoteStyleAurora'
    | 'lyQuoteStyleObsidian'
    | 'lyQuoteStyleEditorial'
    | 'lyQuoteStyleVinyl';
}> = [
  { id: 'aurora', labelKey: 'lyQuoteStyleAurora' },
  { id: 'obsidian', labelKey: 'lyQuoteStyleObsidian' },
  { id: 'editorial', labelKey: 'lyQuoteStyleEditorial' },
  { id: 'vinyl', labelKey: 'lyQuoteStyleVinyl' },
];

const MAX_LINES = 4;

export const QuoteCardModal = memo(function QuoteCardModal({
  open,
  lyricsKey,
  onClose,
}: {
  open: boolean;
  lyricsKey: string | null;
  onClose: () => void;
}) {
  const t = useT();
  const track = useSlice('ui.player_track', (v) => v);
  const accent = useSlice('themes.look', (l) => l?.accent ?? '#ff5500');
  const entry = useSlice((lyricsKey ?? 'lyrics:') as `lyrics:${string}`, (e) => e);

  const allLines = useMemo(() => {
    if (!entry) return [] as string[];
    if (entry.status === 'synced' && entry.lines.length > 0) {
      return entry.lines.map((l) => l.text.trim()).filter(Boolean);
    }
    if (entry.status === 'plain' && entry.plain) {
      return entry.plain
        .split('\n')
        .map((l) => l.trim())
        .filter(Boolean);
    }
    return [];
  }, [entry]);

  const [picked, setPicked] = useState<number[]>([0, 1]);
  const [style, setStyle] = useState<QuoteCardStyle>('aurora');
  const [copied, setCopied] = useState(false);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    if (!open) return;
    setCopied(false);
    setPicked(allLines.length >= 2 ? [0, 1] : allLines.length === 1 ? [0] : []);
  }, [open, allLines.length]);

  const selectedTexts = useMemo(
    () =>
      [...picked]
        .sort((a, b) => a - b)
        .map((idx) => allLines[idx])
        .filter((v): v is string => Boolean(v)),
    [allLines, picked],
  );

  const coverSrc = imageProxyUrl(track?.cover_raw ?? null, 't500x500');

  useEffect(() => {
    if (!open || !canvasRef.current) return;
    void renderQuoteCard(canvasRef.current, {
      lines: selectedTexts.length > 0 ? selectedTexts : [t('lyQuoteSelectHint')],
      title: track?.title ?? '',
      artist: track?.artist ?? '',
      coverSrc,
      style,
      accent,
    });
  }, [open, selectedTexts, track?.title, track?.artist, coverSrc, style, accent, t]);

  const toggleLine = useCallback((idx: number) => {
    setPicked((prev) => {
      if (prev.includes(idx)) return prev.filter((i) => i !== idx);
      if (prev.length >= MAX_LINES) return [...prev.slice(1), idx];
      return [...prev, idx];
    });
  }, []);

  const onDownload = useCallback(() => {
    const canvas = canvasRef.current;
    if (!canvas || selectedTexts.length === 0) return;
    canvas.toBlob((blob) => {
      if (!blob) return;
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `${(track?.title || 'quote').replace(/[^\w\-. ]+/g, '_')}.png`;
      a.click();
      window.setTimeout(() => URL.revokeObjectURL(url), 1000);
    }, 'image/png');
  }, [selectedTexts.length, track?.title]);

  const onCopy = useCallback(() => {
    const canvas = canvasRef.current;
    if (!canvas || selectedTexts.length === 0 || !navigator.clipboard?.write) return;
    canvas.toBlob((blob) => {
      if (!blob) return;
      void navigator.clipboard
        .write([new ClipboardItem({ 'image/png': blob })])
        .then(() => {
          setCopied(true);
          window.setTimeout(() => setCopied(false), 1800);
        })
        .catch(() => {});
    }, 'image/png');
  }, [selectedTexts.length]);

  if (!open) return null;

  return (
    <Modal open={open} bare width={820} closeLabel={t('close')} onClose={onClose} zIndex={140}>
      <div className="ly-qc" data-ui="quote-card-modal">
        <header className="ly-qc__head">
          <div className="ly-qc__lead">
            <span className="ly-qc__ico">
              <SparklesIcon size={16} />
            </span>
            <div>
              <h2 className="ly-qc__title">{t('lyQuoteCardTitle')}</h2>
              <p className="ly-qc__sub">{t('lyQuoteCardSub', { max: MAX_LINES })}</p>
            </div>
          </div>
          <IconButton
            variant="ghost"
            size="sm"
            aria-label={t('close')}
            icon={<CloseIcon size={13} />}
            onClick={onClose}
          />
        </header>

        <div className="ly-qc__body">
          <div className="ly-qc__lines">
            {allLines.length === 0 ? (
              <div className="ly-qc__empty">{t('trLyricsEmpty')}</div>
            ) : (
              allLines.map((line, idx) => {
                const active = picked.includes(idx);
                return (
                  <button
                    key={`${idx}-${line.slice(0, 12)}`}
                    type="button"
                    data-active={active ? 'true' : undefined}
                    className={active ? 'ly-qc__line is-active' : 'ly-qc__line'}
                    onClick={() => toggleLine(idx)}
                  >
                    <span className="ly-qc__line-txt">{line}</span>
                    {active && <CheckIcon size={13} />}
                  </button>
                );
              })
            )}
          </div>

          <div className="ly-qc__preview-col">
            <div className="ly-qc__styles">
              {STYLES.map((item) => (
                <button
                  key={item.id}
                  type="button"
                  className={style === item.id ? 'ly-qc__style is-active' : 'ly-qc__style'}
                  onClick={() => setStyle(item.id)}
                >
                  {t(item.labelKey)}
                </button>
              ))}
            </div>
            <div className="ly-qc__stage">
              <canvas ref={canvasRef} className="ly-qc__canvas" />
            </div>
          </div>
        </div>

        <footer className="ly-qc__foot">
          <Button
            variant="ghost"
            size="md"
            disabled={selectedTexts.length === 0}
            icon={copied ? <CheckIcon size={14} /> : <CopyIcon size={14} />}
            onClick={onCopy}
          >
            {copied ? t('copied') : t('coverCopyImage')}
          </Button>
          <Button
            variant="primary"
            size="md"
            disabled={selectedTexts.length === 0}
            icon={<DownloadIcon size={14} />}
            onClick={onDownload}
          >
            {t('lyQuoteDownloadPng')}
          </Button>
        </footer>
      </div>
    </Modal>
  );
});
