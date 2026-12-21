import { memo, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import {
  Button,
  CheckIcon,
  ChevronDownIcon,
  Input,
  LoaderIcon,
  RefreshIcon,
  Skeleton,
} from '../ui';

export const LyricsFindTab = memo(function LyricsFindTab({
  urn,
  onSwitchPaste,
}: {
  urn: string;
  onSwitchPaste: () => void;
}) {
  const t = useT();
  const find = useSlice('lyrics.find', (f) => f);
  const busy = useSlice('ui.lyrics_editor', (e) => (e?.urn === urn ? e.busy : null));
  const [expanded, setExpanded] = useState<number | null>(null);
  const [selected, setSelected] = useState(0);

  const query = find?.query ?? '';
  const picks = find?.picks ?? [];
  const safeSelected = picks.length > 0 ? Math.min(selected, picks.length - 1) : 0;
  const applyingId = busy?.kind === 'apply' ? busy.lrclib_id : null;
  const isBusy = busy !== null && busy.kind !== 'idle';

  const applyPick = (lrclibId: number) => {
    if (isBusy) return;
    void rpc('ui.lyrics_editor_apply', { urn, lrclib_id: lrclibId }).catch(() => {});
  };

  return (
    <div
      className="ly-attach__body"
      onKeyDown={(e) => {
        if (picks.length === 0) return;
        if (e.key === 'ArrowDown') {
          e.preventDefault();
          setSelected(Math.min(picks.length - 1, safeSelected + 1));
        } else if (e.key === 'ArrowUp') {
          e.preventDefault();
          setSelected(Math.max(0, safeSelected - 1));
        } else if (e.key === 'Enter' && document.activeElement?.tagName !== 'BUTTON') {
          const target = picks[safeSelected];
          if (target) {
            e.preventDefault();
            applyPick(target.lrclib_id);
          }
        }
      }}
    >
      <div className="ly-attach__search">
        <Input
          value={query}
          onChange={(val) => void rpc('lyrics.find_type', { query: val }).catch(() => {})}
          placeholder={t('trLyricsFindPlaceholder')}
        />
        <Button
          variant="ghost"
          size="sm"
          icon={<RefreshIcon size={13} />}
          onClick={() => void rpc('lyrics.find_retry').catch(() => {})}
        >
          {t('retry')}
        </Button>
      </div>

      {find?.loading || find?.searching ? (
        <div className="ly-attach__skels">
          <Skeleton height={54} radius={12} />
          <Skeleton height={54} radius={12} />
          <Skeleton height={54} radius={12} />
        </div>
      ) : find?.failed ? (
        <div className="ly-attach__empty">
          <p className="ly-attach__hint">{t('trLyricsError')}</p>
          <Button
            variant="ghost"
            size="sm"
            icon={<RefreshIcon size={13} />}
            onClick={() => void rpc('lyrics.find_retry').catch(() => {})}
          >
            {t('retry')}
          </Button>
        </div>
      ) : picks.length === 0 ? (
        <div className="ly-attach__empty">
          <p className="ly-attach__hint">{t('trLyricsFindEmpty')}</p>
          <Button variant="ghost" size="sm" onClick={onSwitchPaste}>
            {t('trLyricsPaste')}
          </Button>
        </div>
      ) : (
        <div className="ly-attach__picks">
          {picks.map((pick, idx) => {
            const isOpen = expanded === pick.lrclib_id;
            const isApplying = applyingId === pick.lrclib_id;
            return (
              <div
                key={pick.lrclib_id}
                data-ui="lyrics-candidate"
                data-active={pick.current ? 'true' : undefined}
                className={idx === safeSelected ? 'ly-cand is-selected' : 'ly-cand'}
              >
                <div className="ly-cand__main">
                  <button
                    type="button"
                    className="ly-cand__meta"
                    onClick={() => setExpanded(isOpen ? null : pick.lrclib_id)}
                  >
                    <div className="ly-cand__top">
                      <strong>{pick.title}</strong>
                      <span className="ly-cand__artist">{pick.artist}</span>
                      <span className={pick.same_length ? 'ly-cand__len is-match' : 'ly-cand__len'}>
                        {pick.length}
                      </span>
                      <span className={pick.synced ? 'ly-cand__badge is-synced' : 'ly-cand__badge'}>
                        {pick.synced ? t('lySynced') : t('lyPlain')}
                      </span>
                      {pick.preview.length > 0 && (
                        <span className={isOpen ? 'ly-cand__chev is-open' : 'ly-cand__chev'}>
                          <ChevronDownIcon size={12} />
                        </span>
                      )}
                    </div>
                    {!isOpen && pick.preview.length > 0 && (
                      <p className="ly-cand__prev">{pick.preview.slice(0, 2).join(' / ')}</p>
                    )}
                  </button>
                  <Button
                    variant={pick.current ? 'default' : 'primary'}
                    size="xs"
                    disabled={isBusy}
                    icon={
                      isApplying ? (
                        <LoaderIcon size={12} className="ly-spin" />
                      ) : pick.current ? (
                        <CheckIcon size={12} />
                      ) : undefined
                    }
                    onClick={() => applyPick(pick.lrclib_id)}
                  >
                    {pick.current ? t('lyCurrent') : t('trLyricsUse')}
                  </Button>
                </div>
                {isOpen && pick.preview.length > 0 && (
                  <pre className="ly-cand__full">{pick.preview.join('\n')}</pre>
                )}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
});
