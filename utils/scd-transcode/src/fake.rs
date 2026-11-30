use std::os::unix::fs::PermissionsExt;
use std::path::Path;

const SCRIPT: &str = r#"#!/bin/sh
case "$1" in
  -version) exit 0 ;;
  -hide_banner)
    if [ "$2" = "-encoders" ]; then echo " A....D libmp3lame"; exit 0; fi
    ;;
esac
input=""
last=""
prev=""
for arg in "$@"; do
  if [ "$prev" = "-i" ] && [ -z "$input" ]; then input="$arg"; fi
  prev="$arg"
  last="$arg"
done
if [ "$last" = "$input" ]; then
  echo "  Duration: 00:01:00.50, start: 0.000000" >&2
  exit 1
fi
case "$input" in
  *bad*) echo "boom" >&2; exit 1 ;;
esac
cp "$input" "$last"
"#;

pub fn install(dir: &Path) {
    let path = dir.join("ffmpeg");
    std::fs::write(&path, SCRIPT).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
}
