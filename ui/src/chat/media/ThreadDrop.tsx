import { memo, useEffect, useRef } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatDropLook } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { ImagePlusIcon, LockIcon, StarIcon, TriangleAlertIcon } from '../../ui';
import { attachBrowserFiles } from './pasteImages';

function dragNames(dt: DataTransfer): string[] {
  const out: string[] = [];
  if (dt.files.length > 0) {
    for (let i = 0; i < dt.files.length; i += 1) {
      const f = dt.files[i];
      if (f) out.push(f.name || (f.type.startsWith('image/') ? 'image.png' : 'file.bin'));
    }
    return out;
  }
  if (dt.items.length > 0) {
    for (let i = 0; i < dt.items.length; i += 1) {
      const item = dt.items[i];
      if (item?.kind !== 'file') continue;
      out.push(item.type.startsWith('image/') ? 'image.png' : 'file.bin');
    }
  }
  return out;
}

function lookCopy(look: ChatDropLook, t: ReturnType<typeof useT>) {
  switch (look) {
    case 'open':
      return {
        icon: <ImagePlusIcon size={24} />,
        title: t('chMedDropTitle'),
        hint: t('chMedDropHint'),
        tone: 'open',
      };
    case 'full':
      return {
        icon: <TriangleAlertIcon size={24} />,
        title: t('chMedDropFull'),
        hint: t('chMedDropFullHint'),
        tone: 'warn',
      };
    case 'locked':
      return {
        icon: <StarIcon size={24} filled />,
        title: t('chMedDropLocked'),
        hint: t('chMedDropLockedHint'),
        tone: 'star',
      };
    case 'closed':
      return {
        icon: <LockIcon size={24} />,
        title: t('chMedDropClosed'),
        hint: '',
        tone: 'closed',
      };
    default:
      return null;
  }
}

export const ThreadDrop = memo(function ThreadDrop({ convId }: { convId: string }) {
  const t = useT();
  const drop = useSlice('chat.drop', (d) => d);
  const depthRef = useRef(0);

  useEffect(() => {
    const hasFiles = (e: DragEvent) =>
      Boolean(e.dataTransfer && Array.from(e.dataTransfer.types).includes('Files'));

    const onDragEnter = (e: DragEvent) => {
      if (!hasFiles(e)) return;
      e.preventDefault();
      depthRef.current += 1;
      if (depthRef.current === 1 && e.dataTransfer) {
        const names = dragNames(e.dataTransfer);
        if (names.length > 0) {
          void rpc('chat.drop_hover', { names }).catch(() => {});
        }
      }
    };

    const onDragOver = (e: DragEvent) => {
      if (!hasFiles(e)) return;
      e.preventDefault();
      if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy';
    };

    const onDragLeave = (e: DragEvent) => {
      if (!hasFiles(e)) return;
      depthRef.current = Math.max(0, depthRef.current - 1);
      if (depthRef.current === 0) {
        void rpc('chat.drop_leave').catch(() => {});
      }
    };

    const onDrop = (e: DragEvent) => {
      if (!hasFiles(e)) return;
      e.preventDefault();
      depthRef.current = 0;
      void rpc('chat.drop_leave').catch(() => {});
      const files = Array.from(e.dataTransfer?.files ?? []);
      if (files.length === 0) return;
      void attachBrowserFiles(convId, files, 'image.png');
    };

    window.addEventListener('dragenter', onDragEnter);
    window.addEventListener('dragover', onDragOver);
    window.addEventListener('dragleave', onDragLeave);
    window.addEventListener('drop', onDrop);
    return () => {
      window.removeEventListener('dragenter', onDragEnter);
      window.removeEventListener('dragover', onDragOver);
      window.removeEventListener('dragleave', onDragLeave);
      window.removeEventListener('drop', onDrop);
      if (depthRef.current > 0) {
        depthRef.current = 0;
        void rpc('chat.drop_leave').catch(() => {});
      }
    };
  }, [convId]);

  if (!drop || drop.look === 'none' || drop.conv !== convId) return null;
  const copy = lookCopy(drop.look, t);
  if (!copy) return null;

  return (
    <div data-ui="chat-drop" data-look={drop.look} className={`ch-drop is-${copy.tone}`}>
      <div className="ch-drop__card">
        <span className="ch-drop__ico">{copy.icon}</span>
        <strong className="ch-drop__title">{copy.title}</strong>
        {copy.hint && <span className="ch-drop__hint">{copy.hint}</span>}
      </div>
    </div>
  );
});
