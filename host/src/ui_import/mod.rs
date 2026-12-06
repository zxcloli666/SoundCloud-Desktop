mod types;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice};
use sc_auth::Auth;
use sc_import::{DestinationMode, Import, ImportPhase, ImportSourceKind};
use sc_library::{Library, ListKey, UploadAction, UploadPhase};
use sc_rpc::RpcError;
use tokio::task::AbortHandle;

use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};
use crate::ui_library::display::read_playlist_item;
use crate::ui_library::layout::read_list;
use crate::ui_shell::{ToastTone, push_toast_spec};
use crate::ui_toasts::ToastSpec;

pub use self::types::{
    ImportPasteArgs, ImportPlaylistOption, ImportPlaylistsView, UI_IMPORT_PLAYLISTS_KEY,
    UI_UPLOAD_DIALOG_KEY, UploadDialogView, UploadOpenArgs,
};

#[derive(Default)]
struct State {
    playlists_open: bool,
    upload_open: bool,
    signed_in_after_failure: bool,
    was_logged_in: bool,
    last_phases: HashMap<String, UploadPhase>,
}

#[derive(Clone)]
pub struct ImportUiController {
    state: Arc<Mutex<State>>,
    playlists_slice: Slice<ImportPlaylistsView>,
    upload_slice: Slice<UploadDialogView>,
}

pub struct ImportUiSlices {
    controller: ImportUiController,
}

impl ImportUiController {
    pub(crate) fn close_overlay_if_open(&self, app: &App) -> bool {
        let was_open = {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if !g.upload_open {
                false
            } else {
                g.upload_open = false;
                true
            }
        };
        if was_open {
            self.sync_upload(app);
            return true;
        }
        let import = app.state::<Import>();
        if import.state().dialog_open {
            import.close_dialog();
            return true;
        }
        false
    }

    fn sync_playlists(&self, app: &App) {
        let store = app.store();
        let snap = app.state::<Import>().state();
        let need = snap.dialog_open
            && snap.phase == ImportPhase::Review
            && snap.destination.mode == DestinationMode::Existing;
        let (open_now, close_now) = {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let open_now = need && !g.playlists_open;
            let close_now = !need && g.playlists_open;
            g.playlists_open = need;
            (open_now, close_now)
        };
        let library = app.state::<Library>();
        if open_now {
            library.open(ListKey::MyPlaylists);
        } else if close_now {
            library.close(&ListKey::MyPlaylists);
        }
        if !need {
            set_if_changed(&self.playlists_slice, ImportPlaylistsView::default());
            return;
        }
        let mine = read_list(store, &ListKey::MyPlaylists);
        let items = mine
            .items
            .iter()
            .filter_map(|urn| {
                let item = read_playlist_item(store, urn)?;
                Some(ImportPlaylistOption {
                    urn: item.urn,
                    title: item.title,
                    track_count: item.track_count.unwrap_or(0),
                })
            })
            .collect();
        set_if_changed(
            &self.playlists_slice,
            ImportPlaylistsView {
                loading: mine.loading && mine.items.is_empty(),
                items,
            },
        );
    }

    fn sync_upload(&self, app: &App) {
        let library = app.state::<Library>();
        let ids = library.upload_ids();
        let logged_in = app.state::<Auth>().logged_in();
        let mut active_id: Option<String> = None;
        let mut active_snap = None;
        let mut toasts = Vec::new();

        {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let just_signed_in = logged_in && !g.was_logged_in;
            g.was_logged_in = logged_in;

            for id in &ids {
                let Some(snap) = library.upload(id) else {
                    continue;
                };
                let prev = g.last_phases.insert(id.clone(), snap.phase);
                let was_running =
                    matches!(prev, Some(UploadPhase::Sending | UploadPhase::Processing));

                if was_running && !g.upload_open {
                    match snap.phase {
                        UploadPhase::Done => {
                            let mut spec = ToastSpec::simple(
                                ToastTone::Ok,
                                "upload.done".to_owned(),
                                Some(snap.title.clone()),
                            );
                            if let Some(urn) = &snap.track_urn {
                                spec.action_route =
                                    Some(format!("/track/{}", crate::ui_search::encode_uri(urn)));
                                spec.action_key = Some("open".to_owned());
                            }
                            toasts.push(spec);
                        }
                        UploadPhase::Failed => {
                            toasts.push(ToastSpec::simple(
                                ToastTone::Bad,
                                "upload.failed".to_owned(),
                                None,
                            ));
                        }
                        UploadPhase::Sending | UploadPhase::Processing | UploadPhase::Cancelled => {
                        }
                    }
                }
                active_id = Some(id.clone());
                active_snap = Some(snap);
            }
            g.last_phases.retain(|id, _| ids.contains(id));

            let is_signin_failure = active_snap.as_ref().is_some_and(|u| {
                u.phase == UploadPhase::Failed && u.action == Some(UploadAction::SignIn)
            });
            if !is_signin_failure {
                g.signed_in_after_failure = false;
            } else if just_signed_in {
                g.signed_in_after_failure = true;
                g.upload_open = true;
            }

            let view = UploadDialogView {
                open: g.upload_open,
                active_id,
                signed_in_after_failure: g.signed_in_after_failure,
            };
            drop(g);
            set_if_changed(&self.upload_slice, view);
        }

        for spec in toasts {
            push_toast_spec(app, spec);
        }
    }

    fn sync_all(&self, app: &App) {
        self.sync_playlists(app);
        self.sync_upload(app);
    }
}

pub fn register(app: &mut Builder) -> ImportUiSlices {
    let playlists_slice = app.slice(UI_IMPORT_PLAYLISTS_KEY, ImportPlaylistsView::default());
    let upload_slice = app.slice(UI_UPLOAD_DIALOG_KEY, UploadDialogView::default());
    let controller = ImportUiController {
        state: Arc::new(Mutex::new(State::default())),
        playlists_slice,
        upload_slice,
    };
    app.provide(controller.clone());
    app.method("ui.set_upload_open", set_upload_open);
    app.method("ui.import_paste", import_paste);
    ImportUiSlices { controller }
}

pub fn bind(app: &App, slices: ImportUiSlices) -> AbortHandle {
    let app = app.clone();
    let store = app.store().clone();
    let drawing = app.watch_drawing();
    let controller = slices.controller;
    if *drawing.borrow() {
        controller.sync_all(&app);
    }
    let handle = app.runtime().clone();
    handle
        .spawn(async move {
            run_projection(store, drawing, move |batch| match batch {
                Batch::All => controller.sync_all(&app),
                Batch::Keys(keys) => {
                    let playlists = keys.iter().any(|k| {
                        k == sc_import::STATE_KEY
                            || k == "list:my_playlists"
                            || k.starts_with("playlist:")
                    });
                    let upload = keys.iter().any(|k| {
                        k == sc_library::UPLOADS_KEY
                            || k.starts_with("upload:")
                            || k == sc_auth::SLICE_KEY
                    });
                    if playlists {
                        controller.sync_playlists(&app);
                    }
                    if upload {
                        controller.sync_upload(&app);
                    }
                }
            })
            .await;
        })
        .abort_handle()
}

async fn set_upload_open(app: App, args: UploadOpenArgs) -> Result<UploadDialogView, RpcError> {
    let controller = app.state::<ImportUiController>().clone();
    {
        let mut g = controller
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        g.upload_open = args.open;
    }
    controller.sync_upload(&app);
    Ok(controller.upload_slice.get())
}

async fn import_paste(
    app: App,
    args: ImportPasteArgs,
) -> Result<Option<ImportSourceKind>, RpcError> {
    let text = args.text.trim();
    if text.is_empty() || text.len() > 600 {
        return Ok(None);
    }
    if app.state::<Import>().state().dialog_open {
        return Ok(None);
    }
    let Some(source) = app.state::<Import>().detect(text) else {
        return Ok(None);
    };
    let source_name = match source {
        ImportSourceKind::Spotify => "spotify",
        ImportSourceKind::Yandex => "yandex",
        ImportSourceKind::Youtube => "youtube",
    };
    let mut spec = ToastSpec::simple(ToastTone::Info, format!("import.paste.{source_name}"), None);
    spec.import_link = Some(text.to_owned());
    push_toast_spec(&app, spec);
    Ok(Some(source))
}
