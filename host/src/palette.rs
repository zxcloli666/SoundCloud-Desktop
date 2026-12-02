use sc_app::Builder;
use sc_palette::{CurrentPalette, Palette};
use scd_themes::ThemesHandle;
use tokio::task::AbortHandle;

pub fn follow(app: &Builder, palette: Palette, themes: ThemesHandle) -> AbortHandle {
    let mut current = palette.subscribe();
    themes.set_cover_accent(accent(&current.borrow_and_update()));
    app.runtime()
        .spawn(async move {
            while current.changed().await.is_ok() {
                let next = accent(&current.borrow_and_update());
                themes.set_cover_accent(next);
            }
        })
        .abort_handle()
}

fn accent(current: &Option<CurrentPalette>) -> Option<String> {
    current.as_ref()?.cover.as_ref()?.accent.clone()
}
