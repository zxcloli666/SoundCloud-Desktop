import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { SoundprintBars } from '../library/SoundPrintMasthead';
import { navigate } from '../router';
import { CompassIcon, LibraryIcon, MusicNoteIcon } from '../ui';
import './UserMyMusic.css';

export const UserMyMusic = memo(function UserMyMusic() {
  const t = useT();
  const data = useSlice('ui.user_my_music', (v) => v);

  const onPick = useCallback((genre: string | null) => {
    void rpc('ui.user_set_soundprint_genre', { genre }).catch(() => {});
  }, []);

  if (!data?.visible) return null;

  return (
    <section data-ui="my-music" className="usr-mymusic">
      <div className="usr-mymusic__top">
        <h2 className="usr-mymusic__title">{t('usrMyMusic')}</h2>
        <nav className="usr-mymusic__nav">
          <button type="button" onClick={() => navigate('/library')} className="pp-chip-link">
            <LibraryIcon size={13} />
            <span>{t('navLibrary')}</span>
          </button>
          <button type="button" onClick={() => navigate('/discover')} className="pp-chip-link">
            <CompassIcon size={13} />
            <span>{t('navDiscover')}</span>
          </button>
          <button type="button" onClick={() => navigate('/library/stats')} className="pp-chip-link">
            <MusicNoteIcon size={13} />
            <span>{t('libSoundprint')}</span>
          </button>
        </nav>
      </div>

      <div className="usr-mymusic__sp">
        {data.soundprint.has_data ? (
          <SoundprintBars
            spectrum={data.soundprint.spectrum}
            selected={data.selected_genre}
            onPick={onPick}
          />
        ) : (
          <p className="usr-mymusic__empty">{t('usrMyMusicEmpty')}</p>
        )}
      </div>
    </section>
  );
});
