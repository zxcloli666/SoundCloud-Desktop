import { useCallback, useState } from 'react';
import { rpc, useSlice } from '../core';
import { type MessageKey, useLang, useT } from '../i18n';

function greetingKey(): MessageKey {
  const hour = new Date().getHours();
  if (hour < 5) return 'libGreetNight';
  if (hour < 12) return 'libGreetMorning';
  if (hour < 18) return 'libGreetDay';
  return 'libGreetEvening';
}

export function useSoundPrintMastheadModel() {
  const t = useT();
  const lang = useLang();
  const username = useSlice('ui.library_layout', (l) => l?.username ?? '');
  const avatarRaw = useSlice('ui.library_layout', (l) => l?.avatar_raw ?? null);
  const sessionAvatar = useSlice('auth.session', (s) => s?.user?.avatar_url ?? null);
  const accountAvatar = useSlice('auth.account', (a) => a?.avatar_url ?? null);
  const avatarSrc = avatarRaw ?? sessionAvatar ?? accountAvatar;
  const userUrn = useSlice('auth.session', (s) => s?.user?.urn ?? null);
  const sound = useSlice('ui.library_hub', (h) => h?.soundprint);
  const genre = useSlice('ui.library_hub', (h) => h?.genre ?? null);
  const userLikes = useSlice(
    'auth.session',
    (s) => s?.user?.public_favorites_count ?? s?.user?.likes_count ?? null,
  );
  const hubLikes = useSlice('ui.library_hub', (h) => h?.likes_count ?? null);
  const likesCount = hubLikes ?? userLikes;
  const listenedMs = useSlice('ui.library_hub', (h) => h?.stats_teaser?.listened_ms ?? null);
  const summary =
    likesCount != null || listenedMs != null
      ? t('libLikesMinutes', {
          likes: (likesCount ?? 0).toLocaleString(lang),
          minutes: Math.max(0, Math.round((listenedMs ?? 0) / 60_000)),
        })
      : null;
  const [busy, setBusy] = useState(false);

  const playSound = useCallback(() => {
    setBusy(true);
    void rpc('ui.library_play_sound')
      .catch(() => {})
      .finally(() => setBusy(false));
  }, []);

  return {
    t,
    greetingKey: greetingKey(),
    username,
    avatarSrc,
    userUrn,
    sound,
    genre,
    summary,
    busy,
    playSound,
  };
}
