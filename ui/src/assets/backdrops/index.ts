import auroraTile from './aurora.tile.webp';
import aurora from './aurora.webp';
import candySkyTile from './candy-sky.tile.webp';
import candySky from './candy-sky.webp';
import dunesTile from './dunes.tile.webp';
import dunes from './dunes.webp';
import mistyForestTile from './misty-forest.tile.webp';
import mistyForest from './misty-forest.webp';
import oceanRaysTile from './ocean-rays.tile.webp';
import oceanRays from './ocean-rays.webp';
import paperTile from './paper.tile.webp';
import paper from './paper.webp';
import pastelLakeTile from './pastel-lake.tile.webp';
import pastelLake from './pastel-lake.webp';
import peachCloudsTile from './peach-clouds.tile.webp';
import peachClouds from './peach-clouds.webp';
import satinTile from './satin.tile.webp';
import satin from './satin.webp';
import snowLampTile from './snow-lamp.tile.webp';
import snowLamp from './snow-lamp.webp';
import sunsetCloudsTile from './sunset-clouds.tile.webp';
import sunsetClouds from './sunset-clouds.webp';
import vinylTile from './vinyl.tile.webp';
import vinyl from './vinyl.webp';
import watercolorTile from './watercolor.tile.webp';
import watercolor from './watercolor.webp';

export type BackdropPresetId =
  | 'aurora'
  | 'vinyl'
  | 'sunset-clouds'
  | 'ocean-rays'
  | 'dunes'
  | 'misty-forest'
  | 'snow-lamp'
  | 'satin'
  | 'paper'
  | 'peach-clouds'
  | 'pastel-lake'
  | 'watercolor'
  | 'candy-sky';

export type BackdropPreset = {
  id: BackdropPresetId;
  image: string;
  tile: string;
  tone: 'dark' | 'light';
};

export const BACKDROP_PRESETS: readonly BackdropPreset[] = [
  { id: 'aurora', image: aurora, tile: auroraTile, tone: 'dark' },
  { id: 'vinyl', image: vinyl, tile: vinylTile, tone: 'dark' },
  { id: 'sunset-clouds', image: sunsetClouds, tile: sunsetCloudsTile, tone: 'dark' },
  { id: 'ocean-rays', image: oceanRays, tile: oceanRaysTile, tone: 'dark' },
  { id: 'dunes', image: dunes, tile: dunesTile, tone: 'dark' },
  { id: 'misty-forest', image: mistyForest, tile: mistyForestTile, tone: 'dark' },
  { id: 'snow-lamp', image: snowLamp, tile: snowLampTile, tone: 'dark' },
  { id: 'satin', image: satin, tile: satinTile, tone: 'dark' },
  { id: 'paper', image: paper, tile: paperTile, tone: 'light' },
  { id: 'peach-clouds', image: peachClouds, tile: peachCloudsTile, tone: 'light' },
  { id: 'pastel-lake', image: pastelLake, tile: pastelLakeTile, tone: 'light' },
  { id: 'watercolor', image: watercolor, tile: watercolorTile, tone: 'light' },
  { id: 'candy-sky', image: candySky, tile: candySkyTile, tone: 'light' },
];

const BY_ID = new Map<string, BackdropPreset>(BACKDROP_PRESETS.map((p) => [p.id, p]));

export function backdropPresetOf(id: string | null | undefined): BackdropPreset | null {
  return id ? (BY_ID.get(id) ?? null) : null;
}
