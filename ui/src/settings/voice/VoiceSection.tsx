import { memo } from 'react';
import { useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { ActivationCard } from './ActivationCard';
import { CreditsCard } from './CreditsCard';
import { HeroCard } from './HeroCard';
import { HistoryCard } from './HistoryCard';
import { MicrophonesCard } from './MicrophonesCard';
import { ModeCard } from './ModeCard';
import { ModelsCard } from './ModelsCard';
import { VoiceLocked } from './VoiceLocked';
import { VoicePickerCard } from './VoicePickerCard';
import { YouCard } from './YouCard';
import './voice-settings.css';
import './voice-settings-hero.css';
import './voice-settings-mode.css';
import './voice-settings-cards.css';
import './voice-settings-voices.css';
import './voice-settings-you.css';
import './voice-settings-lists.css';
import './voice-settings-history.css';

export const VoiceSection = memo(function VoiceSection() {
  const star = useSlice('ui.voice_hero', (h) => h?.star ?? true);

  if (!star) {
    return (
      <ProfileScope id="voice-settings-locked">
        <VoiceLocked />
      </ProfileScope>
    );
  }

  return (
    <>
      <ProfileScope id="voice-settings-hero">
        <HeroCard />
      </ProfileScope>
      <ProfileScope id="voice-settings-mode">
        <ModeCard />
      </ProfileScope>
      <ProfileScope id="voice-settings-voices">
        <VoicePickerCard />
      </ProfileScope>
      <ProfileScope id="voice-settings-activation">
        <ActivationCard />
      </ProfileScope>
      <ProfileScope id="voice-settings-mics">
        <MicrophonesCard />
      </ProfileScope>
      <ProfileScope id="voice-settings-you">
        <YouCard />
      </ProfileScope>
      <ProfileScope id="voice-settings-models">
        <ModelsCard />
      </ProfileScope>
      <ProfileScope id="voice-settings-history">
        <HistoryCard />
      </ProfileScope>
      <ProfileScope id="voice-settings-credits">
        <CreditsCard />
      </ProfileScope>
    </>
  );
});
