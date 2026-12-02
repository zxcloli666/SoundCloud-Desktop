#[cfg(any(target_os = "macos", windows))]
use std::process::Command;

#[cfg(target_os = "macos")]
pub fn os_version() -> String {
    let output = Command::new("sw_vers").arg("-productVersion").output();
    parse_sw_vers(&output.map(|output| output.stdout).unwrap_or_default())
}

#[cfg(windows)]
pub fn os_version() -> String {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let output = Command::new("cmd")
        .args(["/C", "ver"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    parse_windows_ver(&output.map(|output| output.stdout).unwrap_or_default())
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn os_version() -> String {
    let text = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    parse_os_release(&text)
}

#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
pub(crate) fn parse_sw_vers(output: &[u8]) -> String {
    first_number(output)
}

#[cfg_attr(not(any(windows, test)), allow(dead_code))]
pub(crate) fn parse_windows_ver(output: &[u8]) -> String {
    first_number(output)
}

#[cfg_attr(not(any(target_os = "macos", windows, test)), allow(dead_code))]
fn first_number(text: &[u8]) -> String {
    String::from_utf8_lossy(text)
        .split_whitespace()
        .map(|word| word.trim_matches(|ch| ch == '[' || ch == ']'))
        .find(|word| word.starts_with(|ch: char| ch.is_ascii_digit()))
        .unwrap_or_default()
        .to_string()
}

#[cfg_attr(all(any(target_os = "macos", windows), not(test)), allow(dead_code))]
pub(crate) fn parse_os_release(text: &str) -> String {
    text.lines()
        .find_map(|line| line.strip_prefix("VERSION_ID="))
        .map(|value| value.trim_matches('"').to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_macos_sw_vers_output() {
        assert_eq!(parse_sw_vers(b"15.1.1\n"), "15.1.1");
        assert_eq!(parse_sw_vers(b"  14.6.1\r\n"), "14.6.1");
        assert_eq!(parse_sw_vers(b""), "");
    }

    #[test]
    fn parses_windows_ver_output() {
        assert_eq!(
            parse_windows_ver(b"\r\nMicrosoft Windows [Version 10.0.22631.4317]\r\n"),
            "10.0.22631.4317"
        );
        assert_eq!(
            parse_windows_ver("Microsoft Windows [Версия 10.0.19045.5011]\n".as_bytes()),
            "10.0.19045.5011"
        );
        assert_eq!(parse_windows_ver(b"no digits here"), "");
    }

    #[test]
    fn parses_linux_os_release_output() {
        let ubuntu = "PRETTY_NAME=\"Ubuntu 24.04.1 LTS\"\nNAME=\"Ubuntu\"\nVERSION_ID=\"24.04\"\n";
        assert_eq!(parse_os_release(ubuntu), "24.04");
        let arch = "NAME=\"Arch Linux\"\nVERSION_ID=20261201\n";
        assert_eq!(parse_os_release(arch), "20261201");
        assert_eq!(parse_os_release("NAME=\"Custom\"\n"), "");
    }

    #[test]
    fn live_os_version_reads_this_system() {
        let version = os_version();
        #[cfg(any(target_os = "macos", windows))]
        {
            assert!(!version.is_empty(), "os_version returned empty");
            assert!(
                version.starts_with(|ch: char| ch.is_ascii_digit()),
                "unexpected os_version: {version}"
            );
        }
        #[cfg(not(any(target_os = "macos", windows)))]
        {
            let expected =
                parse_os_release(&std::fs::read_to_string("/etc/os-release").unwrap_or_default());
            assert_eq!(version, expected);
        }
    }
}
