use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use serde_json::Value;

pub fn sinks() -> Option<Vec<(String, String)>> {
    let output = Command::new("pactl")
        .args(["--format=json", "list", "sinks"])
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    let sinks: Vec<Value> = serde_json::from_slice(&output.stdout).ok()?;
    Some(
        sinks
            .iter()
            .filter_map(|sink| {
                let name = sink.get("name")?.as_str()?;
                let description = sink.get("description")?.as_str()?;
                Some((name.to_owned(), description.to_owned()))
            })
            .collect(),
    )
}

pub fn default_sink() -> Option<String> {
    let output = Command::new("pactl")
        .arg("get-default-sink")
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    let name = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!name.is_empty()).then_some(name)
}

pub fn set_default_sink(name: &str) -> Option<bool> {
    let status = Command::new("pactl")
        .args(["set-default-sink", name])
        .status()
        .ok()?;
    Some(status.success())
}

pub fn watch(mut on_change: impl FnMut() -> bool) -> Result<bool, ()> {
    let mut child = Command::new("pactl")
        .arg("subscribe")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| ())?;
    let stdout = child.stdout.take().ok_or(())?;
    let mut alive = true;
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        if (line.contains("sink") || line.contains("server")) && !on_change() {
            alive = false;
            child.kill().ok();
            break;
        }
    }
    child.wait().ok();
    Ok(alive)
}
