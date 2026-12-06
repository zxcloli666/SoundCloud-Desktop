import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { WallpaperSource } from '../../core/gen/rpc';
import { SettingsBlock, SettingsButton, SettingsSegmented } from '../primitives';

export const WallpaperSearchBox = memo(function WallpaperSearchBox() {
  const [source, setSource] = useState<WallpaperSource>('wallhaven');
  const [query, setQuery] = useState('');
  const [apiKey, setApiKey] = useState('');
  const keySet = useSlice('wallpaper.state', (w) => w?.wallhavenKeySet ?? false);
  const searchKey = `${source}:${query.trim()}:all::false:1`;
  const results = useSlice(`wallpaper_search:${searchKey}`, (s) => s?.items ?? []);
  const loading = useSlice(`wallpaper_search:${searchKey}`, (s) => s?.status === 'loading');

  const run = () => {
    void rpc('wallpaper.search', {
      source,
      query: query.trim(),
      adult: false,
      append: false,
    }).catch(() => {});
  };

  return (
    <SettingsBlock>
      <div className="set-inline-row" style={{ marginBottom: 8 }}>
        <SettingsSegmented
          value={source}
          options={[
            { id: 'wallhaven', label: 'Wallhaven' },
            { id: 'konachan', label: 'Konachan' },
            { id: 'safebooru', label: 'Safebooru' },
          ]}
          onChange={setSource}
        />
        <input
          type="text"
          value={query}
          placeholder="Search..."
          className="set-input"
          style={{ flex: 1, minWidth: 140 }}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter') run();
          }}
        />
        <SettingsButton tone="accent" label={loading ? '...' : 'Go'} onClick={run} />
      </div>

      {source === 'wallhaven' && (
        <div className="set-inline-row" style={{ marginBottom: 8 }}>
          <input
            type="password"
            value={apiKey}
            placeholder={keySet ? 'Wallhaven API key saved' : 'Wallhaven API key'}
            className="set-input"
            style={{ flex: 1 }}
            onChange={(e) => setApiKey(e.target.value)}
          />
          <SettingsButton
            label="Save"
            onClick={() => {
              void rpc('wallpaper.set_api_key', { apiKey }).catch(() => {});
              setApiKey('');
            }}
          />
        </div>
      )}

      {results.length > 0 && (
        <div className="set-thumbs">
          {results.slice(0, 12).map((hit) => (
            <button
              key={hit.id}
              type="button"
              className="set-thumb"
              onClick={() => void rpc('wallpaper.download', { url: hit.full }).catch(() => {})}
            >
              <img src={hit.thumb} alt="" loading="lazy" />
            </button>
          ))}
        </div>
      )}
    </SettingsBlock>
  );
});
