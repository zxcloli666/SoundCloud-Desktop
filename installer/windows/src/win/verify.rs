use std::ffi::c_void;
use std::mem::size_of;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

use windows::Win32::Foundation::{HANDLE, HWND, INVALID_HANDLE_VALUE};
use windows::Win32::Security::Cryptography::{
    CERT_FIND_SUBJECT_CERT, CERT_INFO, CERT_NAME_SIMPLE_DISPLAY_TYPE,
    CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED, CERT_QUERY_FORMAT_FLAG_BINARY,
    CERT_QUERY_OBJECT_FILE, CMSG_SIGNER_INFO, CMSG_SIGNER_INFO_PARAM, CertCloseStore,
    CertFindCertificateInStore, CertFreeCertificateContext, CertGetNameStringW, CryptMsgClose,
    CryptMsgGetParam, CryptQueryObject, HCERTSTORE, PKCS_7_ASN_ENCODING, X509_ASN_ENCODING,
};
use windows::Win32::Security::WinTrust::{
    WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO,
    WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE,
    WinVerifyTrust,
};
use windows::core::{HSTRING, PCWSTR};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn verify_microsoft_signature(path: &Path) -> Result<(), String> {
    verify_authenticode_trust(path)?;
    let signer = read_signer_display_name(path)?;
    if signer != "Microsoft Corporation" {
        return Err(format!("unexpected signer: {signer}"));
    }
    Ok(())
}

fn verify_authenticode_trust(path: &Path) -> Result<(), String> {
    let path_h = HSTRING::from(path);
    let mut file_info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(path_h.as_ptr()),
        hFile: HANDLE::default(),
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 {
            pFile: &mut file_info,
        },
        dwStateAction: WTD_STATEACTION_VERIFY,
        ..WINTRUST_DATA::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let status = unsafe {
        WinVerifyTrust(
            HWND(INVALID_HANDLE_VALUE.0),
            &mut action,
            (&raw mut data).cast::<c_void>(),
        )
    };
    data.dwStateAction = WTD_STATEACTION_CLOSE;
    unsafe {
        let _ = WinVerifyTrust(
            HWND(INVALID_HANDLE_VALUE.0),
            &mut action,
            (&raw mut data).cast::<c_void>(),
        );
    }
    if status != 0 {
        return Err(format!(
            "WinVerifyTrust failed with 0x{:08X}",
            status as u32
        ));
    }
    Ok(())
}

fn read_signer_display_name(path: &Path) -> Result<String, String> {
    let path_h = HSTRING::from(path);
    let mut store = HCERTSTORE::default();
    let mut msg: *mut c_void = std::ptr::null_mut();

    unsafe {
        CryptQueryObject(
            CERT_QUERY_OBJECT_FILE,
            path_h.as_ptr().cast::<c_void>(),
            CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED,
            CERT_QUERY_FORMAT_FLAG_BINARY,
            0,
            None,
            None,
            None,
            Some(&mut store),
            Some(&mut msg),
            None,
        )
    }
    .map_err(|e| format!("CryptQueryObject failed: {e}"))?;

    let result = extract_signer_from_msg(store, msg.cast_const());
    unsafe {
        let _ = CryptMsgClose(Some(msg.cast_const()));
        let _ = CertCloseStore(Some(store), 0);
    }
    result
}

fn extract_signer_from_msg(store: HCERTSTORE, msg: *const c_void) -> Result<String, String> {
    let mut size = 0u32;
    unsafe { CryptMsgGetParam(msg, CMSG_SIGNER_INFO_PARAM, 0, None, &mut size) }
        .map_err(|e| format!("CryptMsgGetParam size failed: {e}"))?;
    if size == 0 {
        return Err("empty signer info".to_owned());
    }
    let mut buf = vec![0u8; size as usize];
    unsafe {
        CryptMsgGetParam(
            msg,
            CMSG_SIGNER_INFO_PARAM,
            0,
            Some(buf.as_mut_ptr().cast::<c_void>()),
            &mut size,
        )
    }
    .map_err(|e| format!("CryptMsgGetParam data failed: {e}"))?;

    let signer = unsafe { &*(buf.as_ptr().cast::<CMSG_SIGNER_INFO>()) };
    let cert_info = CERT_INFO {
        Issuer: signer.Issuer,
        SerialNumber: signer.SerialNumber,
        ..CERT_INFO::default()
    };

    let ctx = unsafe {
        CertFindCertificateInStore(
            store,
            X509_ASN_ENCODING | PKCS_7_ASN_ENCODING,
            0,
            CERT_FIND_SUBJECT_CERT,
            Some((&raw const cert_info).cast::<c_void>()),
            None,
        )
    };
    if ctx.is_null() {
        return Err("signer certificate not found in store".to_owned());
    }
    let mut name_buf = [0u16; 256];
    let len = unsafe {
        CertGetNameStringW(
            ctx.cast_const(),
            CERT_NAME_SIMPLE_DISPLAY_TYPE,
            0,
            None,
            Some(&mut name_buf),
        )
    };
    unsafe {
        let _ = CertFreeCertificateContext(Some(ctx.cast_const()));
    }
    if len <= 1 {
        return Err("empty certificate subject".to_owned());
    }
    let end = (len as usize).saturating_sub(1).min(name_buf.len());
    Ok(String::from_utf16_lossy(&name_buf[..end]))
}

pub fn run_webview2_installer(path: &Path) -> Result<(), String> {
    let status = Command::new(path)
        .args(["/silent", "/install"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err(format!("exit code {:?}", status.code()));
    }
    Ok(())
}
