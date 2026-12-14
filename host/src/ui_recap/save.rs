use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use sc_app::{App, FileFilter, SaveSpec};
use sc_rpc::RpcError;

use super::controller::RecapController;
use super::types::RecapSavePngArgs;

const MAX_PNG_BYTES: usize = 16 * 1024 * 1024;
const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

pub(crate) async fn save_png(app: App, args: RecapSavePngArgs) -> Result<bool, RpcError> {
    let encoded = args
        .png_base64
        .trim()
        .strip_prefix("data:image/png;base64,")
        .unwrap_or(args.png_base64.trim());
    let bytes = STANDARD
        .decode(encoded)
        .map_err(|_| RpcError::new(RpcError::BAD_ARGS, "invalid png payload"))?;
    if bytes.len() < PNG_MAGIC.len() || bytes.len() > MAX_PNG_BYTES || &bytes[..8] != PNG_MAGIC {
        return Err(RpcError::new(RpcError::BAD_ARGS, "invalid png header"));
    }

    let name = sanitize_filename(&args.filename);
    let spec = SaveSpec {
        title: None,
        name,
        filter: Some(FileFilter::new(Some("PNG".to_owned()), &["png"])),
        directory: None,
    };
    let Some(path) = app.ports().picker.save(spec).await? else {
        return Ok(false);
    };
    tokio::task::spawn_blocking(move || std::fs::write(&path, &bytes))
        .await
        .map_err(|err| RpcError::new(RpcError::INTERNAL, format!("write task: {err}")))?
        .map_err(|err| RpcError::new(RpcError::INTERNAL, format!("write png: {err}")))?;
    app.state::<RecapController>().set_share_saved(&app, true);
    Ok(true)
}

fn sanitize_filename(raw: &str) -> String {
    let clean: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect();
    let trimmed = clean.trim_matches('.');
    if trimmed.is_empty() {
        "soundcloud-recap.png".to_owned()
    } else if trimmed.ends_with(".png") {
        trimmed.to_owned()
    } else {
        format!("{trimmed}.png")
    }
}
