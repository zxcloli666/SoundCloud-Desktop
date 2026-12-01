use sc_app::{App, Builder, PickText};
use sc_rpc::RpcError;
use serde::Deserialize;
use ts_rs::TS;

use crate::ThemesHandle;
use crate::custom_assets::CssAssetItem;
use crate::fonts::FontSlice;
use crate::look::{CoverPalette, ResolvedScheme};
use crate::probe::{ProbeReport, ProbeVerdict};
use crate::safe_mode::PanicResult;

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RefreshArgs {
    #[serde(default)]
    #[ts(optional)]
    pub manual: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ThemeIdArgs {
    pub id: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RollbackArgs {
    pub id: String,
    #[serde(default)]
    #[ts(optional)]
    pub pinned: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EnabledArgs {
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PinnedArgs {
    pub id: String,
    pub pinned: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AutoUpdateArgs {
    pub auto_update: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AliveArgs {
    pub alive: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SystemSchemeArgs {
    pub scheme: ResolvedScheme,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssetNameArgs {
    pub name: String,
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("themes.refresh", refresh)
        .method("themes.install", install)
        .method("themes.activate", activate)
        .method("themes.try_start", try_start)
        .method("themes.try_keep", try_keep)
        .method("themes.try_revert", try_revert)
        .method("themes.deactivate", deactivate)
        .method("themes.uninstall", uninstall)
        .method("themes.update", update)
        .method("themes.rollback", rollback)
        .method("themes.set_enabled", set_enabled)
        .method("themes.set_pinned", set_pinned)
        .method("themes.set_auto_update", set_auto_update)
        .method("themes.alive", alive)
        .method("themes.mark_reload", mark_reload)
        .method("themes.probe", probe)
        .method("themes.set_system_scheme", set_system_scheme)
        .method("themes.set_cover_palette", set_cover_palette)
        .method("themes.panic_toggle", panic_toggle)
        .method("themes.css_asset_add", css_asset_add)
        .method("themes.css_asset_remove", css_asset_remove)
        .method("themes.font_pick", font_pick)
        .method("themes.font_remove", font_remove)
        .method("themes.clear_error", clear_error);
}

fn rpc_err(message: String) -> RpcError {
    RpcError::new(RpcError::INTERNAL, message)
}

async fn refresh(app: App, args: Option<RefreshArgs>) -> Result<(), RpcError> {
    let manual = args.and_then(|a| a.manual).unwrap_or(true);
    app.state::<ThemesHandle>()
        .refresh(manual)
        .await
        .map_err(rpc_err)
}

async fn install(app: App, args: ThemeIdArgs) -> Result<(), RpcError> {
    app.state::<ThemesHandle>()
        .install(&args.id)
        .await
        .map_err(rpc_err)
}

async fn activate(app: App, args: ThemeIdArgs) -> Result<(), RpcError> {
    app.state::<ThemesHandle>()
        .activate(&args.id)
        .await
        .map_err(rpc_err)
}

async fn try_start(app: App, args: ThemeIdArgs) -> Result<(), RpcError> {
    app.state::<ThemesHandle>()
        .start_trial(&args.id)
        .await
        .map_err(rpc_err)
}

async fn try_keep(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<ThemesHandle>().keep_trial();
    Ok(())
}

async fn try_revert(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<ThemesHandle>().revert_trial();
    Ok(())
}

async fn deactivate(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<ThemesHandle>().deactivate();
    Ok(())
}

async fn uninstall(app: App, args: ThemeIdArgs) -> Result<(), RpcError> {
    app.state::<ThemesHandle>().uninstall(&args.id);
    Ok(())
}

async fn update(app: App, args: ThemeIdArgs) -> Result<(), RpcError> {
    app.state::<ThemesHandle>()
        .update(&args.id)
        .await
        .map_err(rpc_err)
}

async fn rollback(app: App, args: RollbackArgs) -> Result<(), RpcError> {
    app.state::<ThemesHandle>()
        .rollback(&args.id, args.pinned.unwrap_or(true));
    Ok(())
}

async fn set_enabled(app: App, args: EnabledArgs) -> Result<(), RpcError> {
    app.state::<ThemesHandle>().set_enabled(args.enabled);
    Ok(())
}

async fn set_pinned(app: App, args: PinnedArgs) -> Result<(), RpcError> {
    app.state::<ThemesHandle>()
        .set_pinned(&args.id, args.pinned);
    Ok(())
}

async fn set_auto_update(app: App, args: AutoUpdateArgs) -> Result<(), RpcError> {
    app.state::<ThemesHandle>()
        .set_auto_update(args.auto_update);
    Ok(())
}

async fn alive(app: App, args: AliveArgs) -> Result<(), RpcError> {
    app.state::<ThemesHandle>().report_alive(args.alive);
    Ok(())
}

async fn mark_reload(app: App, _: ()) -> Result<bool, RpcError> {
    Ok(app.state::<ThemesHandle>().mark_reload())
}

async fn probe(app: App, args: ProbeReport) -> Result<ProbeVerdict, RpcError> {
    Ok(app.state::<ThemesHandle>().submit_probe(&args))
}

async fn set_system_scheme(app: App, args: SystemSchemeArgs) -> Result<(), RpcError> {
    app.state::<ThemesHandle>().set_system_scheme(args.scheme);
    Ok(())
}

async fn set_cover_palette(app: App, args: Option<CoverPalette>) -> Result<(), RpcError> {
    app.state::<ThemesHandle>().set_cover_palette(args);
    Ok(())
}

async fn panic_toggle(app: App, _: ()) -> Result<PanicResult, RpcError> {
    Ok(app.state::<ThemesHandle>().panic_toggle())
}

async fn css_asset_add(app: App, args: Option<PickText>) -> Result<Option<CssAssetItem>, RpcError> {
    app.state::<ThemesHandle>()
        .pick_css_asset(args.unwrap_or_default())
        .await
        .map_err(rpc_err)
}

async fn css_asset_remove(app: App, args: AssetNameArgs) -> Result<(), RpcError> {
    app.state::<ThemesHandle>()
        .remove_css_asset(&args.name)
        .map_err(rpc_err)
}

async fn font_pick(app: App, args: Option<PickText>) -> Result<Option<FontSlice>, RpcError> {
    app.state::<ThemesHandle>()
        .pick_font(args.unwrap_or_default())
        .await
        .map_err(rpc_err)
}

async fn font_remove(app: App, _: ()) -> Result<FontSlice, RpcError> {
    Ok(app.state::<ThemesHandle>().remove_font())
}

async fn clear_error(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<ThemesHandle>().clear_error();
    Ok(())
}
