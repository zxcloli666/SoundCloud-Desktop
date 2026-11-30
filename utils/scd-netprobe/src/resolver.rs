#[cfg(unix)]
pub fn dns_not_found_texts() -> Vec<String> {
    [libc::EAI_NONAME, libc::EAI_NODATA]
        .into_iter()
        .map(|code| {
            let text = unsafe { std::ffi::CStr::from_ptr(libc::gai_strerror(code)) };
            text.to_string_lossy().into_owned()
        })
        .filter(|text| !text.is_empty())
        .collect()
}

#[cfg(not(unix))]
pub fn dns_not_found_texts() -> Vec<String> {
    Vec::new()
}

#[cfg(all(test, unix))]
mod tests {
    use super::dns_not_found_texts;

    #[test]
    fn the_resolver_names_its_not_found_errors() {
        let texts = dns_not_found_texts();
        assert!(!texts.is_empty());
        assert!(texts.iter().all(|text| !text.trim().is_empty()));
    }
}
