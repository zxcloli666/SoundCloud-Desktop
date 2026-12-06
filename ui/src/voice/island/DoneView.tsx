import { Fragment, memo } from 'react';
import type { VoiceId, VoiceIslandItem } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CountdownRing } from '../CountdownRing';
import { VxUndo } from '../icons';
import { itemIcon } from '../intentIcon';
import { VoiceAvatar } from '../VoiceAvatar';
import { voiceById } from '../voices';
import { IconTile, IslandText, KeyCap } from './parts';

function Stack({ items }: { items: VoiceIslandItem[] }) {
  if (items.length <= 1) {
    const first = items[0];
    const tone = first?.intent === 'undo' ? 'muted' : 'accent';
    return <IconTile tone={tone}>{first ? itemIcon(first, 17) : null}</IconTile>;
  }
  const shown = items.slice(0, 3);
  return (
    <span className="vx-stack">
      {shown.map((item, i) => (
        <Fragment key={`${item.intent}-${i}`}>
          {i > 0 && <span aria-hidden="true" className="vx-stack__sep" />}
          {itemIcon(item, 15)}
        </Fragment>
      ))}
    </span>
  );
}

export const DoneView = memo(function DoneView({
  heard,
  items,
  voiceId,
  speaking,
  undoId,
  undoMs,
  mac,
  held,
  onUndo,
}: {
  heard: string;
  items: VoiceIslandItem[];
  voiceId: VoiceId;
  speaking: boolean;
  undoId: string | null;
  undoMs: number;
  mac: boolean;
  held: boolean;
  onUndo: () => void;
}) {
  const t = useT();
  const title = items.map((item) => item.display).join(', ');

  return (
    <>
      {speaking ? (
        <VoiceAvatar voice={voiceById(voiceId)} size={40} speaking />
      ) : (
        <Stack items={items} />
      )}
      <IslandText title={title} sub={heard ? t('vxQuote', { text: heard }) : undefined} />
      {undoId && (
        <button type="button" onClick={onUndo} className="vx-undo-chip">
          <CountdownRing ms={undoMs} size={20} paused={held}>
            <VxUndo size={10} />
          </CountdownRing>
          <span>{t('vxHudUndo')}</span>
          <KeyCap>{mac ? '⌘Z' : 'Ctrl Z'}</KeyCap>
        </button>
      )}
    </>
  );
});
