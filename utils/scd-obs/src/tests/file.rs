use std::fs;
use std::path::Path;

use tempfile::tempdir;

use crate::file::TextFile;

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

#[test]
fn writes_only_when_the_text_changes() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("now.txt");
    let mut file = TextFile::default();
    assert_eq!(file.sync(Some(&path), "M83 - Midnight City"), None);
    assert_eq!(read(&path), "M83 - Midnight City");
    fs::write(&path, "touched by someone else").unwrap();
    assert_eq!(file.sync(Some(&path), "M83 - Midnight City"), None);
    assert_eq!(read(&path), "touched by someone else");
    assert_eq!(file.sync(Some(&path), "Next"), None);
    assert_eq!(read(&path), "Next");
}

#[test]
fn leaves_no_temp_file_behind() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("now.txt");
    let mut file = TextFile::default();
    file.sync(Some(&path), "one");
    file.sync(Some(&path), "two");
    let names: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, ["now.txt"]);
}

#[test]
fn stale_text_from_an_earlier_run_is_replaced_at_once() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("now.txt");
    fs::write(&path, "old session").unwrap();
    let mut file = TextFile::default();
    file.sync(Some(&path), "");
    assert_eq!(read(&path), "");
}

#[test]
fn turning_off_clears_the_file() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("now.txt");
    let mut file = TextFile::default();
    file.sync(Some(&path), "M83 - Midnight City");
    assert_eq!(file.sync(None, "M83 - Midnight City"), None);
    assert_eq!(read(&path), "");
    file.sync(None, "Next");
    assert_eq!(read(&path), "");
}

#[test]
fn moving_to_another_file_clears_the_old_one() {
    let dir = tempdir().unwrap();
    let first = dir.path().join("a.txt");
    let second = dir.path().join("b.txt");
    let mut file = TextFile::default();
    file.sync(Some(&first), "song");
    assert_eq!(file.sync(Some(&second), "song"), None);
    assert_eq!(read(&first), "");
    assert_eq!(read(&second), "song");
}

#[test]
fn a_missing_folder_is_an_error_that_heals() {
    let dir = tempdir().unwrap();
    let folder = dir.path().join("later");
    let path = folder.join("now.txt");
    let mut file = TextFile::default();
    assert!(file.sync(Some(&path), "song").is_some());
    assert!(file.sync(Some(&path), "song").is_some());
    fs::create_dir(&folder).unwrap();
    assert_eq!(file.sync(Some(&path), "song"), None);
    assert_eq!(read(&path), "song");
}
