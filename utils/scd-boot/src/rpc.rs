use sc_app::{App, Builder};
use sc_rpc::RpcError;

use crate::render_mode::{RenderModeSetArgs, RenderModeState};
use crate::zoom::ReportDprArgs;
use crate::{BootHandle, RenderModeError};

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("render_mode.get", render_mode_get)
        .method("render_mode.set", render_mode_set)
        .method("render_mode.restart", render_mode_restart)
        .method("app.restart", app_restart)
        .method("window.report_dpr", report_dpr);
}

async fn render_mode_get(app: App, _: ()) -> Result<RenderModeState, RpcError> {
    Ok(app.state::<BootHandle>().render_mode())
}

async fn render_mode_set(app: App, args: RenderModeSetArgs) -> Result<RenderModeState, RpcError> {
    app.state::<BootHandle>()
        .set_software_rendering(args.software_rendering)
        .map_err(|error| match error {
            RenderModeError::Unsupported => RpcError::new(
                "unsupported",
                "software rendering is not supported on this platform",
            ),
            RenderModeError::Io(io_error) => RpcError::internal(io_error.to_string()),
        })
}

async fn render_mode_restart(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<BootHandle>().request_restart();
    Ok(())
}

async fn app_restart(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<BootHandle>().request_restart();
    Ok(())
}

async fn report_dpr(app: App, args: ReportDprArgs) -> Result<(), RpcError> {
    if !args.dpr.is_finite() || args.dpr <= 0.0 {
        return Err(RpcError::new(
            RpcError::BAD_ARGS,
            "dpr must be a positive finite number",
        ));
    }
    app.state::<BootHandle>().report_main_dpr(args.dpr);
    Ok(())
}
