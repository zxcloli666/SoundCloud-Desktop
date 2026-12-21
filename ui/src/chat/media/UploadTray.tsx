import { memo, useLayoutEffect, useRef } from 'react';
import { isPageVisible, rpc, useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { useLang, useT } from '../../i18n';
import { ChevronDownIcon, ChevronUpIcon, TriangleAlertIcon, UploadIcon } from '../../ui';
import { tPlural } from '../threadFormat';
import { TrayRow } from './TrayRow';

export const UploadTray = memo(function UploadTray({
  currentConvId = null,
  place = 'thread',
  onSpace,
}: {
  currentConvId?: string | null;
  place?: 'thread' | 'dock';
  onSpace?: (px: number) => void;
}) {
  const t = useT();
  const lang = useLang();
  const idx = useSlice('ui.chat_upload_index', (u) => u);
  const rootRef = useRef<HTMLDivElement | null>(null);

  const total = idx?.tray_total ?? 0;
  const done = idx?.tray_done ?? 0;
  const failed = idx?.tray_failed ?? 0;
  const open = idx?.tray_open ?? false;

  useLayoutEffect(() => {
    if (!onSpace) return;
    const el = rootRef.current;
    if (!el || total === 0) {
      onSpace(0);
      return;
    }
    const report = () => {
      if (!isPageVisible()) return;
      onSpace(Math.ceil(el.offsetHeight));
    };
    report();
    const ro = new ResizeObserver(report);
    ro.observe(el);
    return () => {
      ro.disconnect();
      onSpace(0);
    };
  }, [onSpace, total]);

  if (!idx || total === 0) return null;

  const heading =
    failed > 0
      ? tPlural(t, lang, failed, 'chMedRowFailedOne', 'chMedRowFailedFew', 'chMedRowFailedOther')
      : t('chMedTraySending', { done, total });

  return (
    <ProfileScope id="chat-upload-tray">
      <div
        ref={rootRef}
        data-ui="chat-upload-tray"
        data-place={place}
        data-open={open ? '' : undefined}
        className={place === 'dock' ? 'ch-up-tray is-dock' : 'ch-up-tray'}
      >
        {open && (
          <div className="ch-up-tray__panel">
            {idx.tray_meta.map((meta) => (
              <TrayRow
                key={meta.id}
                meta={meta}
                showChatTitle={currentConvId === null || meta.conv_id !== currentConvId}
              />
            ))}
          </div>
        )}
        <button
          type="button"
          onClick={() => void rpc('ui.chat_tray_toggle').catch(() => {})}
          aria-expanded={open}
          className={failed > 0 ? 'ch-up-tray__pill is-failed' : 'ch-up-tray__pill'}
        >
          {failed > 0 ? <TriangleAlertIcon size={13} /> : <UploadIcon size={13} />}
          <span className="ch-up-tray__label">{heading}</span>
          {open ? <ChevronDownIcon size={14} /> : <ChevronUpIcon size={14} />}
        </button>
      </div>
    </ProfileScope>
  );
});
