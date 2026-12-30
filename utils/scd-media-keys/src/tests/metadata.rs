use super::*;

#[test]
fn metadata_extracts_display_fields_album_cover_and_duration() {
    let track = sample_track(
        1,
        "Night Drive",
        "Wave Artist",
        Some("https://i1.sndcdn.com/artworks-abc-large.jpg"),
        Some("https://i1.sndcdn.com/avatars-xyz-large.jpg"),
        Some("Midnight EP"),
        185_000,
    );
    let meta = metadata_of(&track, None);
    assert_eq!(meta.title, "Night Drive");
    assert_eq!(meta.artist, "Wave Artist");
    assert_eq!(meta.album.as_deref(), Some("Midnight EP"));
    assert_eq!(
        meta.cover_url.as_deref(),
        Some("https://i1.sndcdn.com/artworks-abc-t500x500.jpg")
    );
    assert_eq!(meta.duration, Some(Duration::from_secs(185)));

    let decoded = metadata_of(&track, Some(186.5));
    assert_eq!(decoded.duration, Some(Duration::from_millis(186_500)));

    let fallback = sample_track(
        2,
        "No Art",
        "Uploader",
        Some("local://cover/2"),
        Some("https://i1.sndcdn.com/avatars-xyz-large.jpg"),
        None,
        0,
    );
    assert_eq!(
        cover_url_of(&fallback).as_deref(),
        Some("https://i1.sndcdn.com/avatars-xyz-t500x500.jpg")
    );
    assert_eq!(metadata_of(&fallback, None).album, None);
    assert_eq!(metadata_of(&fallback, None).duration, None);
}

#[test]
fn souvlaki_event_mapping_handles_keys_and_relative_seeks() {
    assert_eq!(
        map_event(MediaControlEvent::Play),
        Some(MediaKeyEvent::Play)
    );
    assert_eq!(
        map_event(MediaControlEvent::Pause),
        Some(MediaKeyEvent::Pause)
    );
    assert_eq!(
        map_event(MediaControlEvent::Toggle),
        Some(MediaKeyEvent::Toggle)
    );
    assert_eq!(
        map_event(MediaControlEvent::Stop),
        Some(MediaKeyEvent::Stop)
    );
    assert_eq!(
        map_event(MediaControlEvent::Next),
        Some(MediaKeyEvent::Next)
    );
    assert_eq!(
        map_event(MediaControlEvent::Previous),
        Some(MediaKeyEvent::Previous)
    );
    assert_eq!(
        map_event(MediaControlEvent::SetPosition(MediaPosition(
            Duration::from_secs(42)
        ))),
        Some(MediaKeyEvent::Seek(Duration::from_secs(42)))
    );
    assert_eq!(
        map_event(MediaControlEvent::Seek(SeekDirection::Forward)),
        Some(MediaKeyEvent::SeekRelative(10.0))
    );
    assert_eq!(
        map_event(MediaControlEvent::Seek(SeekDirection::Backward)),
        Some(MediaKeyEvent::SeekRelative(-10.0))
    );
    assert_eq!(
        map_event(MediaControlEvent::SeekBy(
            SeekDirection::Forward,
            Duration::from_secs(5)
        )),
        Some(MediaKeyEvent::SeekRelative(5.0))
    );
    assert_eq!(
        map_event(MediaControlEvent::SeekBy(
            SeekDirection::Backward,
            Duration::from_secs(15)
        )),
        Some(MediaKeyEvent::SeekRelative(-15.0))
    );
    assert_eq!(
        map_event(MediaControlEvent::Raise),
        Some(MediaKeyEvent::Raise)
    );
    assert_eq!(
        map_event(MediaControlEvent::Quit),
        Some(MediaKeyEvent::Quit)
    );
    assert_eq!(map_event(MediaControlEvent::SetVolume(0.5)), None);
    assert_eq!(
        map_event(MediaControlEvent::OpenUri("https://example.com".into())),
        None
    );
}

#[tokio::test]
async fn remote_cover_cache_replaces_https_url_with_local_file_url() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        if let Ok((mut stream, _)) = listener.accept().await {
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf).await;
            let body = b"\x89PNG\r\n\x1a\nfake";
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes()).await;
            let _ = stream.write_all(body).await;
        }
    });

    let dir = tempfile::tempdir().unwrap();
    let mut cfg = NetConfig::new(dir.path(), dir.path().join("cache"));
    cfg.images_upstream = format!("http://{addr}");
    let net = Net::new(cfg).unwrap();
    let cache =
        crate::MediaCoverCache::new(net, dir.path().join("media-covers")).with_replace_https(true);
    let url = "https://i1.sndcdn.com/artworks-test-t500x500.jpg";
    let local = cache.fetch_and_cache(url).await.unwrap();
    assert!(
        local.starts_with("file://"),
        "expected file URL, got {local}"
    );
    let cached = cache.cached_url(url).unwrap();
    assert_eq!(cached, local);
    server.abort();
}
