import { memo, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { Avatar, BanIcon, IconButton, LoaderIcon } from '../ui';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

export const PlayerBlockBtn = memo(function PlayerBlockBtn() {
  const t = useT();
  const view = useSlice('ui.player_block', (v) => v);
  const btnRef = useRef<HTMLSpanElement | null>(null);
  const popRef = useRef<HTMLDivElement | null>(null);
  const [pos, setPos] = useState<{ left: number; bottom: number }>({ left: 16, bottom: 90 });

  const open = view?.open ?? false;
  const targets = view?.targets ?? [];
  const busyId = view?.busy_id ?? null;

  useEffect(() => {
    if (!open) return;
    const rect = btnRef.current?.getBoundingClientRect();
    if (rect) {
      const width = 300;
      const left = Math.max(12, Math.min(window.innerWidth - width - 12, rect.right - width));
      const bottom = Math.max(12, window.innerHeight - rect.top + 10);
      setPos({ left, bottom });
    }
    const onDown = (e: MouseEvent) => {
      const target = e.target as Node | null;
      if (btnRef.current?.contains(target) || popRef.current?.contains(target)) return;
      void rpc('ui.player_block_set_open', { open: false }).catch(() => {});
    };
    window.addEventListener('mousedown', onDown, true);
    return () => window.removeEventListener('mousedown', onDown, true);
  }, [open]);

  if (targets.length === 0) {
    return (
      <IconButton
        variant="ghost"
        size="md"
        round
        disabled
        aria-label={t('apBlockTitle')}
        title={t('apBlockTitle')}
        data-ui="player-block"
        className="npb-btn"
        icon={<BanIcon size={15} />}
      />
    );
  }

  return (
    <>
      <span ref={btnRef} style={{ display: 'inline-flex' }}>
        <IconButton
          variant="ghost"
          size="md"
          round
          active={open}
          aria-expanded={open}
          aria-label={t('apBlockTitle')}
          title={t('apBlockTitle')}
          data-ui="player-block"
          className="npb-btn"
          icon={<BanIcon size={15} />}
          onClick={() => void rpc('ui.player_block_set_open', { open: !open }).catch(() => {})}
        />
      </span>
      {open &&
        createPortal(
          <div
            ref={popRef}
            data-ui="player-block-popover"
            className="npb-block-pop"
            style={{ left: pos.left, bottom: pos.bottom }}
          >
            <div className="npb-block-pop__head">
              <span className="npb-block-pop__badge">
                <BanIcon size={14} />
              </span>
              <div>
                <div className="npb-block-pop__title">{t('apBlockTitle')}</div>
                <div className="npb-block-pop__hint">{t('apBlockHint')}</div>
              </div>
            </div>
            <div className="npb-block-pop__list">
              {targets.map((target) => {
                const key = `${target.kind}:${target.id}`;
                const busy = busyId === key;
                return (
                  <div key={key} className="npb-block-row">
                    <Avatar src={target.avatar_url} alt={target.name} size={32} />
                    <div className="npb-block-row__meta">
                      <div className="npb-block-row__name">{target.name}</div>
                      <div className="npb-block-row__kind">
                        {target.kind === 'artist' ? t('apBlockKindArtist') : t('apBlockKindUser')}
                      </div>
                    </div>
                    <button
                      type="button"
                      disabled={busy}
                      aria-pressed={target.blocked}
                      className={target.blocked ? 'npb-block-act is-blocked' : 'npb-block-act'}
                      onClick={() =>
                        void rpc('ui.player_toggle_block', {
                          kind: target.kind,
                          id: target.id,
                        }).catch(() => {})
                      }
                    >
                      {busy ? (
                        <LoaderIcon size={12} className="ap-spin" />
                      ) : (
                        !target.blocked && <BanIcon size={12} />
                      )}
                      <span>{target.blocked ? t('apUnblockAction') : t('apBlockAction')}</span>
                    </button>
                  </div>
                );
              })}
            </div>
          </div>,
          portalRoot(),
        )}
    </>
  );
});
