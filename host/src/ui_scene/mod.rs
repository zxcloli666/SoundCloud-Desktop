mod build;
mod types;

use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice, Store};
use tokio::task::AbortHandle;

pub use self::build::{build_ambient, build_deck, build_glow, build_moments};
pub use self::types::{
    AmbientSceneView, DeckSceneMotion, DeckSceneView, GlowSceneView, MomentsSceneView,
    UI_SCENE_AMBIENT_KEY, UI_SCENE_DECK_KEY, UI_SCENE_GLOW_KEY, UI_SCENE_MOMENTS_KEY,
};
use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};

#[derive(Default)]
struct MomentsInput {
    cover_raw: Option<String>,
    tint: Option<[String; 2]>,
}

#[derive(Clone)]
pub(crate) struct SceneController {
    moments_input: Arc<Mutex<MomentsInput>>,
    moments_slice: Arc<Mutex<Option<Slice<MomentsSceneView>>>>,
}

impl SceneController {
    fn new() -> Self {
        Self {
            moments_input: Arc::new(Mutex::new(MomentsInput::default())),
            moments_slice: Arc::new(Mutex::new(None)),
        }
    }

    fn attach_moments(&self, slice: Slice<MomentsSceneView>) {
        *self
            .moments_slice
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(slice);
    }

    pub(crate) fn set_moments(
        &self,
        app: &App,
        cover_raw: Option<String>,
        tint: Option<[String; 2]>,
    ) {
        {
            let mut g = self
                .moments_input
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if g.cover_raw == cover_raw && g.tint == tint {
                return;
            }
            g.cover_raw = cover_raw;
            g.tint = tint;
        }
        if app.drawing() {
            self.push_moments(app.store());
        }
    }

    fn push_moments(&self, store: &Store) {
        let view = self.snapshot_moments(store);
        let guard = self
            .moments_slice
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(slice) = guard.as_ref() {
            set_if_changed(slice, view);
        }
    }

    fn snapshot_moments(&self, store: &Store) -> MomentsSceneView {
        let g = self
            .moments_input
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        build_moments(store, g.cover_raw.clone(), g.tint.as_ref())
    }
}

pub(crate) fn set_moments_scene(app: &App, cover_raw: Option<String>, tint: Option<[String; 2]>) {
    app.state::<SceneController>()
        .set_moments(app, cover_raw, tint);
}

pub struct SceneSlices {
    pub deck: Slice<DeckSceneView>,
    pub glow: Slice<GlowSceneView>,
    pub ambient: Slice<AmbientSceneView>,
    pub moments: Slice<MomentsSceneView>,
}

pub fn register(app: &mut Builder) -> SceneSlices {
    let controller = SceneController::new();
    app.provide(controller.clone());
    let store = app.store().clone();
    SceneSlices {
        deck: app.slice(UI_SCENE_DECK_KEY, build_deck(&store)),
        glow: app.slice(UI_SCENE_GLOW_KEY, build_glow(&store)),
        ambient: app.slice(UI_SCENE_AMBIENT_KEY, build_ambient(&store)),
        moments: app.slice(UI_SCENE_MOMENTS_KEY, controller.snapshot_moments(&store)),
    }
}

pub fn bind(app: &App, slices: SceneSlices) -> AbortHandle {
    let store = app.store().clone();
    let drawing = app.watch_drawing();
    let controller = app.state::<SceneController>().clone();
    controller.attach_moments(slices.moments.clone());

    let push_all = {
        let store = store.clone();
        let deck = slices.deck.clone();
        let glow = slices.glow.clone();
        let ambient = slices.ambient.clone();
        let controller = controller.clone();
        move || {
            set_if_changed(&deck, build_deck(&store));
            set_if_changed(&glow, build_glow(&store));
            set_if_changed(&ambient, build_ambient(&store));
            controller.push_moments(&store);
        }
    };
    push_all();

    app.runtime()
        .spawn(async move {
            run_projection(store.clone(), drawing, move |batch| {
                let hit = match &batch {
                    Batch::All => true,
                    Batch::Keys(keys) => keys.iter().any(|k| build::is_relevant(k, &store)),
                };
                if hit {
                    push_all();
                }
            })
            .await;
        })
        .abort_handle()
}
