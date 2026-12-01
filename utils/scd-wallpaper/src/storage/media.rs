use percent_encoding::percent_decode_str;
use sc_app::{Request, Response};

use crate::storage::WallpaperStorage;
use crate::storage::format::{content_type_for, is_safe_name, is_supported_file};

impl WallpaperStorage {
    pub async fn serve_media(&self, request: &Request) -> Response {
        let decoded = percent_decode_str(&request.path).decode_utf8_lossy();
        let name = decoded.as_ref();
        if !is_safe_name(name) {
            return Response::new(400);
        }
        if !is_supported_file(name) {
            return Response::new(404);
        }
        let path = self.dir.join(name);
        let Ok(meta) = tokio::fs::metadata(&path).await else {
            return Response::new(404);
        };
        if !meta.is_file() {
            return Response::new(404);
        }
        let Ok(bytes) = tokio::fs::read(&path).await else {
            return Response::new(404);
        };
        let ct = content_type_for(name, &bytes);
        Response::bytes(ct, bytes).header("cache-control", "public, max-age=31536000, immutable")
    }
}
