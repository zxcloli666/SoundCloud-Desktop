import { memo, useEffect } from 'react';
import { rpc } from '../core';
import { ProfileScope } from '../core/profile';
import { DiscoverAtlas } from './DiscoverAtlas';
import { DiscoverCatalog } from './DiscoverCatalog';
import { DiscoverCharts } from './DiscoverCharts';
import { DiscoverStations } from './DiscoverStations';
import { DiscoverTerritory } from './DiscoverTerritory';
import './DiscoverPage.css';

export const DiscoverPage = memo(function DiscoverPage() {
  useEffect(() => {
    void rpc('ui.discover_mount', { mounted: true }).catch(() => {});
    return () => {
      void rpc('ui.hover_track', { urn: null, preview: false, hard: false }).catch(() => {});
      void rpc('ui.discover_mount', { mounted: false }).catch(() => {});
    };
  }, []);

  return (
    <section data-ui="page" data-page="discover" className="at-page">
      <div className="at-wrap">
        <section data-ui="discover-atlas" className="at-deck">
          <ProfileScope id="discover-atlas">
            <DiscoverAtlas />
          </ProfileScope>
          <ProfileScope id="discover-territory">
            <DiscoverTerritory />
          </ProfileScope>
        </section>

        <ProfileScope id="discover-stations">
          <DiscoverStations />
        </ProfileScope>

        <ProfileScope id="discover-charts">
          <DiscoverCharts />
        </ProfileScope>

        <ProfileScope id="discover-catalog">
          <DiscoverCatalog />
        </ProfileScope>
      </div>
    </section>
  );
});
