use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

const FILE: &str = "call_device.json";
const MAX_LEN: usize = 64;

#[derive(Serialize, Deserialize)]
struct Stored {
    device_id: String,
}

pub fn id(data_dir: &Path) -> String {
    let path = data_dir.join(FILE);
    if let Ok(raw) = fs::read(&path)
        && let Ok(stored) = serde_json::from_slice::<Stored>(&raw)
    {
        let id = stored.device_id.trim();
        if !id.is_empty() && id.len() <= MAX_LEN {
            return id.to_owned();
        }
    }
    let id = Uuid::new_v4().to_string();
    let raw = serde_json::to_vec(&Stored {
        device_id: id.clone(),
    })
    .expect("a device id serializes to json");
    let temp = path.with_extension("tmp");
    let saved = fs::create_dir_all(data_dir)
        .and_then(|()| fs::write(&temp, raw))
        .and_then(|()| fs::rename(&temp, &path));
    if let Err(error) = saved {
        tracing::warn!(%error, "device id was not saved");
        let _ = fs::remove_file(&temp);
    }
    id
}
