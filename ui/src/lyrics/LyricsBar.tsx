import { memo, type ReactNode } from 'react';
import { rpc, useCapabilities, useMobileUi, useSlice } from '../core';
import type { LyricsEntry, Source } from '../core/gen/rpc';
import { useT } from '../i18n';
import { LoaderIcon, PencilIcon, RotateCcwIcon, UserIcon, WifiOffIcon } from '../ui';
import { LyricsAlignButton } from './LyricsAlignButton';
import './LyricsBar.css';

const SOURCE_LABELS: Record<Source, string> = {
  lrclib: 'LRCLib',
  musixmatch: 'Musixmatch',
  genius: 'Genius',
  netease: 'NetEase',
  self_gen: 'AI',
  user: '',
  none: '',
};

const SourceMark = memo(function SourceMark({ entry }: { entry: LyricsEntry }) {
  const t = useT();
  if (entry.own) {
    return (
      <span className="ly-bar__source-wrap">
        <span data-ui="lyrics-own" title={t('lyOwnHint')} className="ly-bar__own">
          <UserIcon size={10} />
          <span>{t('trLyricsOwn')}</span>
          {entry.lrclib_id != null && <span className="ly-bar__own-sub">· LRCLib</span>}
        </span>
        {entry.unsynced && (
          <span
            role="img"
            aria-label={t('lyUnsynced')}
            title={t('lyUnsynced')}
            className="ly-bar__unsynced"
          >
            <WifiOffIcon size={10} />
          </span>
        )}
      </span>
    );
  }
  const label = entry.source === 'self_gen' ? t('lySelfGenerated') : SOURCE_LABELS[entry.source];
  if (!label) return <span />;
  return <span className="ly-bar__source">{label}</span>;
});

export const LyricsBar = memo(function LyricsBar({
  urn,
  entry,
  onEdit,
  children,
}: {
  urn: string;
  entry: LyricsEntry;
  onEdit: () => void;
  children?: ReactNode;
}) {
  const t = useT();
  const caps = useCapabilities();
  const mobile = useMobileUi();
  const resetting = useSlice('ui.lyrics_editor', (e) => e?.urn === urn && e.busy.kind === 'reset');

  const reset = () => {
    void rpc('ui.lyrics_editor_reset', { urn }).catch(() => {});
  };

  return (
    <div className="ly-bar">
      <SourceMark entry={entry} />
      {children}
      <div className="ly-bar__actions">
        {caps.lyrics_align && !mobile && (
          <LyricsAlignButton urn={urn} entry={entry} variant="bar" />
        )}
        {entry.own && (
          <button
            type="button"
            disabled={resetting}
            title={t('lyAutomaticHint')}
            onClick={reset}
            className="ly-bar__btn"
          >
            {resetting ? <LoaderIcon size={13} className="ly-spin" /> : <RotateCcwIcon size={13} />}
            <span>{t('lyAutomatic')}</span>
          </button>
        )}
        <button type="button" onClick={onEdit} className="ly-bar__btn">
          <PencilIcon size={13} />
          <span>{t('trLyricsEdit')}</span>
        </button>
      </div>
    </div>
  );
});
