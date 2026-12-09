use std::fs;
use std::path::Path;

use crate::download_bytes;

pub const WEBVIEW2_EVERGREEN_URL: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";
pub const WEBVIEW2_ASSET_NAME: &str = "MicrosoftEdgeWebview2Setup.exe";

pub fn fetch_webview2_bootstrapper(out_path: &Path) -> Result<u64, String> {
    let bytes = download_bytes(WEBVIEW2_EVERGREEN_URL)?;
    if bytes.len() < 64 * 1024 || !bytes.starts_with(b"MZ") {
        return Err(format!(
            "downloaded WebView2 bootstrapper is invalid ({} bytes)",
            bytes.len()
        ));
    }
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    fs::write(out_path, &bytes).map_err(|e| format!("write {}: {e}", out_path.display()))?;

    #[cfg(windows)]
    verify_microsoft_authenticode(out_path)?;

    Ok(bytes.len() as u64)
}

#[cfg(windows)]
fn verify_microsoft_authenticode(path: &Path) -> Result<(), String> {
    use crate::run_command_output;
    use std::process::Command;

    let escaped = path.display().to_string().replace('\'', "''");
    let script = format!(
        "$sig = Get-AuthenticodeSignature -FilePath '{escaped}'; \
         if ($sig.Status -ne 'Valid') {{ throw ('status=' + $sig.Status) }}; \
         if ($sig.SignerCertificate.Subject -notlike '*CN=Microsoft Corporation*') {{ throw ('subject=' + $sig.SignerCertificate.Subject) }}; \
         Write-Output $sig.SignerCertificate.Subject"
    );
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
    run_command_output(&mut cmd, "verify Microsoft Authenticode")?;
    Ok(())
}
