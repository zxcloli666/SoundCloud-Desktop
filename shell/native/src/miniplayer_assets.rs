use std::sync::Arc;

use scd_host::Host;
use scd_miniplayer::MiniPlayerModel;
use scd_native_ui::{CoverLoader, CoverSource};
use scd_paint::ImageCache;
use scd_surface::SurfaceWindow;
use tao::event_loop::EventLoopProxy;
use tokio::runtime::Handle;
use tokio::task::AbortHandle;

use crate::UserEvent;
use crate::events::MiniPlayerEvent;

#[derive(Default)]
pub(crate) struct MiniPlayerMedia {
    covers: Option<CoverLoader>,
    waveform_urn: Option<String>,
    waveform_bars: Vec<f32>,
    waveform_task: Option<AbortHandle>,
}

impl MiniPlayerMedia {
    pub(crate) fn waveform_state(&self) -> (Option<String>, Vec<f32>) {
        (self.waveform_urn.clone(), self.waveform_bars.clone())
    }

    pub(crate) fn set_waveform(&mut self, urn: String, bars: Vec<f32>) -> bool {
        if self.waveform_urn.as_deref() != Some(urn.as_str()) {
            return false;
        }
        self.waveform_bars = bars;
        true
    }

    pub(crate) fn abort_waveform(&mut self) {
        if let Some(task) = self.waveform_task.take() {
            task.abort();
        }
    }

    pub(crate) fn ensure_covers(&mut self, host: &Host, runtime: &Handle) {
        self.covers.get_or_insert_with(|| {
            CoverLoader::new(
                Some(host.net()),
                Some(host.native_menu_local_cover()),
                Some(runtime.clone()),
                16,
            )
        });
    }

    pub(crate) fn drain_covers(&mut self, cache: &mut ImageCache) -> bool {
        self.covers.as_mut().is_some_and(|c| c.drain_ready(cache))
    }

    pub(crate) fn request_assets(
        &mut self,
        cache: &mut ImageCache,
        surface: &SurfaceWindow,
        proxy: &EventLoopProxy<UserEvent>,
        host: &Host,
        model: &MiniPlayerModel,
    ) {
        let scale = surface.scale_factor();
        if let Some(track) = &model.track {
            if let Some(url) = track.cover_url.as_deref() {
                self.request_cover(cache, url, (50.0 * scale).ceil().max(50.0) as u32, proxy);
            }
            if self.waveform_urn.as_deref() != Some(track.urn.as_str()) {
                self.start_waveform(proxy, host, &track.urn);
            }
        } else {
            self.abort_waveform();
            self.waveform_urn = None;
            self.waveform_bars.clear();
        }
        if let Some(url) = model.up_next.as_ref().and_then(|u| u.cover_url.as_deref()) {
            self.request_cover(cache, url, (24.0 * scale).ceil().max(24.0) as u32, proxy);
        }
    }

    pub(crate) fn peek_cover(
        &mut self,
        cache: &mut ImageCache,
        url: &str,
        px: u32,
    ) -> Option<String> {
        self.covers
            .as_mut()?
            .ensure_cover(cache, &cover_source(url), (px, px), Arc::new(|| {}))
    }

    fn start_waveform(&mut self, proxy: &EventLoopProxy<UserEvent>, host: &Host, urn: &str) {
        self.abort_waveform();
        self.waveform_urn = Some(urn.to_owned());
        self.waveform_bars.clear();
        let Some(wurl) = host
            .app()
            .store()
            .get(&format!("track:{urn}"))
            .and_then(|s| s.value.get("waveform_url")?.as_str().map(str::to_owned))
            .filter(|u| !u.trim().is_empty())
        else {
            return;
        };
        let ready_proxy = proxy.clone();
        self.waveform_task = Some(host.spawn_miniplayer_waveform(
            urn.to_owned(),
            wurl,
            move |done_urn, bars| {
                let _ =
                    ready_proxy.send_event(UserEvent::MiniPlayer(MiniPlayerEvent::WaveformReady {
                        urn: done_urn,
                        bars,
                    }));
            },
        ));
    }

    fn request_cover(
        &mut self,
        cache: &mut ImageCache,
        url: &str,
        px: u32,
        proxy: &EventLoopProxy<UserEvent>,
    ) {
        let ready_proxy = proxy.clone();
        if let Some(covers) = self.covers.as_mut() {
            let _ = covers.ensure_cover(
                cache,
                &cover_source(url),
                (px, px),
                Arc::new(move || {
                    let _ =
                        ready_proxy.send_event(UserEvent::MiniPlayer(MiniPlayerEvent::CoverReady));
                }),
            );
        }
    }
}

fn cover_source(url: &str) -> CoverSource {
    if url.starts_with("/m/local/") {
        CoverSource::LocalTrack(url.to_owned())
    } else {
        CoverSource::Remote(url.to_owned())
    }
}
