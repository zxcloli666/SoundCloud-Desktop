import { memo } from 'react';
import { SyncStatusChip } from '../sync';
import { Avatar, ShuffleIcon } from '../ui';
import { SoundprintBars } from './SoundprintBars';
import { useSoundPrintMastheadModel } from './useSoundPrintMasthead';

export const DesktopSoundPrintMasthead = memo(function DesktopSoundPrintMasthead({
  showSoundprint = true,
}: {
  showSoundprint?: boolean;
}) {
  const { t, greetingKey, username, avatarSrc, sound, genre, busy, playSound } =
    useSoundPrintMastheadModel();

  return (
    <section id="soundprint" className="lib-masthead">
      <div className="lib-masthead__top">
        <Avatar src={avatarSrc} alt={username} size={76} />
        <div data-ui="greeting" className="lib-masthead__greet">
          <p className="lib-masthead__eyebrow">{t('navLibrary')}</p>
          <h1 className="lib-masthead__title">{t(greetingKey, { name: username })}</h1>
          <div style={{ marginTop: 10 }}>
            <SyncStatusChip quietWhenSynced />
          </div>
        </div>
        <button type="button" disabled={busy} onClick={playSound} className="lib-masthead__cta">
          <ShuffleIcon size={17} />
          <span>{t('libPlayYourSound')}</span>
        </button>
      </div>
      {showSoundprint && sound?.has_data && (
        <div className="lib-masthead__sp">
          <SoundprintBars spectrum={sound.spectrum} selected={genre} />
        </div>
      )}
    </section>
  );
});
