import { memo } from 'react';
import { useSlice } from '../core';
import type { GlowSceneView } from '../core/gen/rpc';
import { usePathname } from '../router';
import { useReducedMotion } from '../ui';
import {
  type GlowLevel,
  type PageGlowData,
  packList,
  sameGlow,
  unpackList,
} from './backgroundComparators';
import { PageGlowCanvas } from './PageGlowCanvas';

const ArtistPageGlow = memo(function ArtistPageGlow({
  scene,
  reduced,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
}) {
  const packed = useSlice('ui.artist_hero', (h) => {
    if (!h?.loaded) return null;
    const colors = h.glow.length > 0 ? packList(h.glow) : '';
    const stars = h.has_star && h.aura ? packList(h.aura.orbs) : '';
    return `${h.has_star ? 'star' : 'page'}::${colors}::${stars}`;
  });
  const [lvl = 'calm', rawColors = '', rawStars = ''] = packed ? packed.split('::') : [];
  return (
    <PageGlowCanvas
      scene={scene}
      reduced={reduced}
      data={{
        level: packed ? (lvl as GlowLevel) : 'calm',
        colors: unpackList(rawColors),
        stars: unpackList(rawStars),
      }}
    />
  );
});

const UserPageGlow = memo(function UserPageGlow({
  scene,
  reduced,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
}) {
  const packed = useSlice('ui.user_hero', (h) => {
    if (!h?.loaded) return null;
    const colors = h.glow.length > 0 ? packList(h.glow) : '';
    const stars = h.has_star && h.aura ? packList(h.aura.orbs) : '';
    return `${h.has_star ? 'star' : 'page'}::${colors}::${stars}`;
  });
  const [lvl = 'calm', rawColors = '', rawStars = ''] = packed ? packed.split('::') : [];
  return (
    <PageGlowCanvas
      scene={scene}
      reduced={reduced}
      data={{
        level: packed ? (lvl as GlowLevel) : 'calm',
        colors: unpackList(rawColors),
        stars: unpackList(rawStars),
      }}
    />
  );
});

const AlbumPageGlow = memo(function AlbumPageGlow({
  scene,
  reduced,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
}) {
  const packed = useSlice('ui.album_hero', (h) => {
    if (!h?.loaded) return null;
    const colors = h.aura ? packList(h.aura.orbs) : '';
    return `${h.has_star ? 'star' : 'page'}::${colors}`;
  });
  const [lvl = 'calm', rawColors = ''] = packed ? packed.split('::') : [];
  return (
    <PageGlowCanvas
      scene={scene}
      reduced={reduced}
      data={{
        level: packed ? (lvl as GlowLevel) : 'calm',
        colors: unpackList(rawColors),
        stars: null,
      }}
    />
  );
});

const PlaylistPageGlow = memo(function PlaylistPageGlow({
  scene,
  reduced,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
}) {
  const packed = useSlice('ui.playlist_hero', (h) => {
    if (!h?.loaded) return null;
    const cols = h.genres
      .slice(0, 3)
      .map((g) => g.color)
      .filter(Boolean);
    return `page::${packList(cols)}`;
  });
  const [, rawColors = ''] = packed ? packed.split('::') : [];
  return (
    <PageGlowCanvas
      scene={scene}
      reduced={reduced}
      data={{
        level: packed ? 'page' : 'calm',
        colors: unpackList(rawColors),
        stars: null,
      }}
    />
  );
});

const TrackPageGlow = memo(function TrackPageGlow({
  scene,
  reduced,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
}) {
  const packed = useSlice('ui.track_hero', (h) => (h?.loaded ? `page::${packList(h.glow)}` : null));
  const [, rawColors = ''] = packed ? packed.split('::') : [];
  return (
    <PageGlowCanvas
      scene={scene}
      reduced={reduced}
      data={{
        level: packed ? 'page' : 'calm',
        colors: unpackList(rawColors),
        stars: null,
      }}
    />
  );
});

const LibraryPageGlow = memo(function LibraryPageGlow({
  scene,
  reduced,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
}) {
  const rawColors = useSlice('ui.library_hub', (h) => {
    if (!h?.soundprint?.has_data) return null;
    const cols = h.soundprint.spectrum
      .slice(0, 3)
      .map((g) => g.color)
      .filter(Boolean);
    if (cols.length > 0) return packList(cols);
    return h.soundprint.tint ?? null;
  });
  return (
    <PageGlowCanvas
      scene={scene}
      reduced={reduced}
      data={{
        level: 'calm',
        colors: unpackList(rawColors),
        stars: null,
      }}
    />
  );
});

const DiscoverPageGlow = memo(function DiscoverPageGlow({
  scene,
  reduced,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
}) {
  const color = useSlice('ui.discover_atlas', (a) => a?.active_color ?? null);
  return (
    <PageGlowCanvas
      scene={scene}
      reduced={reduced}
      data={{
        level: color ? 'page' : 'calm',
        colors: color ? [color] : null,
        stars: null,
        noMotion: true,
      }}
    />
  );
});

const CALM_DATA: PageGlowData = { level: 'calm', colors: null, stars: null };
const STAR_PAGE_DATA: PageGlowData = { level: 'page', colors: null, stars: null };

export const PageGlow = memo(function PageGlow() {
  const pathname = usePathname();
  const reduced = useReducedMotion();
  const scene = useSlice('ui.scene_glow', (s) => s, sameGlow);

  if (/^\/artist\//.test(pathname)) {
    return <ArtistPageGlow scene={scene} reduced={reduced} />;
  }
  if (/^\/user\//.test(pathname)) {
    return <UserPageGlow scene={scene} reduced={reduced} />;
  }
  if (/^\/album\//.test(pathname)) {
    return <AlbumPageGlow scene={scene} reduced={reduced} />;
  }
  if (/^\/playlist\//.test(pathname)) {
    return <PlaylistPageGlow scene={scene} reduced={reduced} />;
  }
  if (/^\/track\//.test(pathname)) {
    return <TrackPageGlow scene={scene} reduced={reduced} />;
  }
  if (/^\/library\/?$/.test(pathname)) {
    return <LibraryPageGlow scene={scene} reduced={reduced} />;
  }
  if (/^\/discover\/?$/.test(pathname)) {
    return <DiscoverPageGlow scene={scene} reduced={reduced} />;
  }
  if (/^\/star(?:\/|$)/.test(pathname)) {
    return <PageGlowCanvas scene={scene} reduced={reduced} data={STAR_PAGE_DATA} />;
  }
  return <PageGlowCanvas scene={scene} reduced={reduced} data={CALM_DATA} />;
});
