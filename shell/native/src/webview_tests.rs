use std::fs;
use std::sync::Arc;
use std::time::Duration;

use sc_app::{PortError, Window as WindowPort};
use scd_host::{Host, Setup};
use wry::DragDropEvent;

use super::forward_drag_drop;

struct DummyWindow;

impl WindowPort for DummyWindow {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn close(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
        Ok(())
    }
    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

fn silent_wav() -> Vec<u8> {
    let samples = 4410u32;
    let data_len = samples * 2;
    let mut buf = Vec::with_capacity(44 + data_len as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_len).to_le_bytes());
    buf.extend_from_slice(b"WAVEfmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&44_100u32.to_le_bytes());
    buf.extend_from_slice(&88_200u32.to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_len.to_le_bytes());
    buf.resize(44 + data_len as usize, 0);
    buf
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn forwards_audio_drag_drop_into_host_local_library() {
    let dir = tempfile::tempdir().unwrap();
    let wav = dir.path().join("sample.wav");
    fs::write(&wav, silent_wav()).unwrap();

    let host = Host::start(
        Setup::in_dir(dir.path().join("data")),
        Arc::new(DummyWindow),
        None,
    )
    .await
    .unwrap();

    forward_drag_drop(
        &host,
        DragDropEvent::Enter {
            paths: vec![wav.clone()],
            position: (10, 10),
        },
    );
    let entered = host.app().store().get("local.import").unwrap().value;
    assert_eq!(entered["dragging"], 1);

    forward_drag_drop(&host, DragDropEvent::Leave);
    let left = host.app().store().get("local.import").unwrap().value;
    assert!(left["dragging"].is_null());

    let mut bus = host.app().store().bus().subscribe();
    forward_drag_drop(
        &host,
        DragDropEvent::Drop {
            paths: vec![wav],
            position: (10, 10),
        },
    );

    let imported = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if let Some(slice) = host.app().store().get("local.library")
                && slice.value["count"] == 1
            {
                return true;
            }
            let _ = bus.recv().await;
        }
    })
    .await
    .unwrap_or(false);
    assert!(
        imported,
        "dropped wav should be imported into local.library"
    );
}
