use std::fs;
use std::path::{Path, PathBuf};

use sc_api::testing::Reply;
use scd_wallpaper::{DesktopReader, Reading, WALLPAPER_EXTENSIONS, WallpaperConfig};
use serde_json::json;

use super::media;

const PALETTES: [([u8; 3], [u8; 3], [u8; 3]); 8] = [
    ([255, 85, 0], [180, 48, 122], [18, 14, 34]),
    ([40, 175, 255], [116, 75, 240], [12, 18, 38]),
    ([54, 214, 152], [28, 118, 120], [10, 24, 30]),
    ([255, 112, 166], [255, 198, 92], [32, 16, 44]),
    ([134, 92, 255], [244, 63, 158], [16, 12, 34]),
    ([245, 158, 11], [239, 68, 68], [28, 14, 22]),
    ([14, 165, 233], [34, 211, 238], [10, 20, 42]),
    ([168, 85, 247], [59, 130, 246], [15, 16, 36]),
];

struct PreviewDesktop {
    path: PathBuf,
}

impl DesktopReader for PreviewDesktop {
    fn current(&self) -> Reading {
        let path = self.path.clone();
        Box::pin(async move { Some(path) })
    }

    fn formats(&self) -> &'static [&'static str] {
        &WALLPAPER_EXTENSIONS
    }
}

pub fn seed_profile(root: &Path) {
    let wall_dir = root.join("cache").join("wallpapers");
    fs::create_dir_all(&wall_dir).unwrap();
    for (idx, name) in ["aurora.png", "synthwave.png", "midnight.png"]
        .iter()
        .enumerate()
    {
        fs::write(wall_dir.join(name), media::render_cover(PALETTES[idx])).unwrap();
    }
    fs::write(
        root.join("preview-desktop.png"),
        media::render_cover(([90, 142, 255], [220, 96, 214], [14, 16, 36])),
    )
    .unwrap();

    let images_dir = root.join("images");
    for page in 1..=2 {
        for idx in 0..8 {
            let p = PALETTES[(idx + (page - 1) * 3) % PALETTES.len()];
            let thumb = format!("https://th.wallhaven.cc/small/preview-{page}-{idx}.png");
            media::write_cover(&images_dir, &thumb, p);
        }
    }
    for idx in 0..8 {
        let p = PALETTES[(idx + 2) % PALETTES.len()];
        let thumb = format!("https://i.pinimg.com/474x/preview-{idx}.png");
        media::write_cover(&images_dir, &thumb, p);
    }
}

pub fn wallpaper_config(root: &Path) -> WallpaperConfig {
    WallpaperConfig::custom(Box::new(PreviewDesktop {
        path: root.join("preview-desktop.png"),
    }))
}

pub fn answer_relay(url: &str) -> Option<Reply> {
    if url.contains("wallhaven.cc/api/v1/search") {
        let page = if url.contains("page=2") { 2 } else { 1 };
        let items: Vec<_> = (0..8)
            .map(|idx| {
                let id = format!("wh-{page}-{idx}");
                json!({
                    "id": id,
                    "path": format!("https://w.wallhaven.cc/full/preview-{page}-{idx}.png"),
                    "resolution": "2560x1440",
                    "thumbs": {
                        "small": format!("https://th.wallhaven.cc/small/preview-{page}-{idx}.png"),
                    }
                })
            })
            .collect();
        let body = json!({
            "data": items,
            "meta": { "last_page": 2 }
        });
        return Some(Reply::json(200, &body.to_string()));
    }
    if url.contains("pinterest.com/resource/BaseSearchResource") {
        let items: Vec<_> = (0..8)
            .map(|idx| {
                let thumb = format!("https://i.pinimg.com/474x/preview-{idx}.png");
                json!({
                    "id": format!("pin-{idx}"),
                    "images": {
                        "474x": { "url": thumb },
                        "orig": { "url": thumb, "width": 1920, "height": 1080 }
                    }
                })
            })
            .collect();
        let body = json!({
            "resource_response": {
                "data": { "results": items },
                "bookmark": "-end-"
            }
        });
        return Some(Reply::json(200, &body.to_string()));
    }
    None
}
