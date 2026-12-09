import { memo } from 'react';
import { rpc } from '../core';
import type { SoundSection } from '../core/gen/rpc';
import { useT } from '../i18n';
import { ExpandIcon, IconButton, ShrinkIcon } from '../ui';

export const ExpandBtn = memo(function ExpandBtn({
  full,
  section,
  onToggle,
}: {
  full: boolean;
  section: Exclude<SoundSection, 'main'>;
  onToggle?: () => void;
}) {
  const t = useT();
  const label = full ? t('sndCollapse') : t('sndExpand');
  return (
    <IconButton
      variant="ghost"
      size="sm"
      round
      data-ui="sound-expand"
      aria-expanded={full}
      title={label}
      aria-label={label}
      icon={full ? <ShrinkIcon size={13} /> : <ExpandIcon size={13} />}
      onClick={() => {
        onToggle?.();
        void rpc('ui.toggle_sound_section', { section }).catch(() => {});
      }}
    />
  );
});
