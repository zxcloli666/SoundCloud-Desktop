use std::ffi::c_void;
use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;

use crate::macos_perm::process_tap_supported;
use crate::macos_tap_ffi::{
    AUDIO_OBJECT_UNKNOWN, AudioBufferList, AudioDeviceCreateIOProcIDWithBlock,
    AudioDeviceDestroyIOProcID, AudioDeviceIOProcID, AudioDeviceStart, AudioDeviceStop,
    AudioHardwareCreateAggregateDevice, AudioHardwareDestroyAggregateDevice, AudioObjectID,
    DestroyProcessTapFn, OSStatus, build_aggregate_dict, build_tap_description, query_sample_rate,
    read_buffer_list, resolve_tap_symbols,
};
use crate::types::{CHUNK_CHANNEL_CAP, CaptureError, CaptureSession, CaptureSource, PcmChunk};

type IoBlock =
    RcBlock<dyn Fn(*const c_void, *const c_void, *const c_void, *mut c_void, *const c_void)>;

struct TapGuard {
    tap_id: AudioObjectID,
    aggregate_id: AudioObjectID,
    proc_id: AudioDeviceIOProcID,
    started: bool,
    destroy_tap: DestroyProcessTapFn,
    _block: Option<IoBlock>,
}

unsafe impl Send for TapGuard {}

impl Drop for TapGuard {
    fn drop(&mut self) {
        unsafe {
            if self.started && !self.proc_id.is_null() {
                let _ = AudioDeviceStop(self.aggregate_id, self.proc_id);
            }
            if !self.proc_id.is_null() {
                let _ = AudioDeviceDestroyIOProcID(self.aggregate_id, self.proc_id);
            }
            self._block.take();
            if self.aggregate_id != AUDIO_OBJECT_UNKNOWN {
                let _ = AudioHardwareDestroyAggregateDevice(self.aggregate_id);
            }
            if self.tap_id != AUDIO_OBJECT_UNKNOWN {
                let _ = (self.destroy_tap)(self.tap_id);
            }
        }
    }
}

pub(crate) fn start_system_tap() -> Result<CaptureSession, CaptureError> {
    if !process_tap_supported() {
        return Err(CaptureError::Unsupported(CaptureSource::System));
    }
    let (create_tap, destroy_tap) = resolve_tap_symbols()?;
    let (desc, tap_uuid) = build_tap_description()?;

    let mut tap_id: AudioObjectID = AUDIO_OBJECT_UNKNOWN;
    let status = unsafe { create_tap(Retained::as_ptr(&desc) as *mut AnyObject, &mut tap_id) };
    if status != 0 || tap_id == AUDIO_OBJECT_UNKNOWN {
        return Err(map_tap_status(status));
    }

    let mut guard = TapGuard {
        tap_id,
        aggregate_id: AUDIO_OBJECT_UNKNOWN,
        proc_id: ptr::null_mut(),
        started: false,
        destroy_tap,
        _block: None,
    };

    let agg_dict = build_aggregate_dict(&tap_uuid);
    let mut agg_id: AudioObjectID = AUDIO_OBJECT_UNKNOWN;
    let agg_status = unsafe {
        AudioHardwareCreateAggregateDevice(
            Retained::as_ptr(&agg_dict).cast::<c_void>(),
            &mut agg_id,
        )
    };
    if agg_status != 0 || agg_id == AUDIO_OBJECT_UNKNOWN {
        return Err(CaptureError::Other(format!(
            "aggregate device creation failed (status {agg_status})"
        )));
    }
    guard.aggregate_id = agg_id;

    let sample_rate = query_sample_rate(agg_id, tap_id);
    let (tx, rx) = sync_channel(CHUNK_CHANNEL_CAP);
    let stop = Arc::new(AtomicBool::new(false));
    let block = build_io_block(tx, stop.clone(), sample_rate);

    let mut proc_id: AudioDeviceIOProcID = ptr::null_mut();
    let io_status = unsafe {
        AudioDeviceCreateIOProcIDWithBlock(
            &mut proc_id,
            agg_id,
            ptr::null_mut(),
            RcBlock::as_ptr(&block).cast::<c_void>(),
        )
    };
    if io_status != 0 || proc_id.is_null() {
        return Err(CaptureError::Other(format!(
            "AudioDeviceCreateIOProcIDWithBlock failed (status {io_status})"
        )));
    }
    guard.proc_id = proc_id;
    guard._block = Some(block);

    let start_status = unsafe { AudioDeviceStart(agg_id, proc_id) };
    if start_status != 0 {
        return Err(map_tap_status(start_status));
    }
    guard.started = true;

    Ok(CaptureSession::from_guard(rx, stop, Box::new(guard)))
}

fn build_io_block(tx: SyncSender<PcmChunk>, stop: Arc<AtomicBool>, sample_rate: u32) -> IoBlock {
    RcBlock::new(
        move |_now: *const c_void,
              input_data: *const c_void,
              _input_time: *const c_void,
              _output_data: *mut c_void,
              _output_time: *const c_void| {
            if stop.load(Ordering::Relaxed) || input_data.is_null() {
                return;
            }
            let chunk =
                unsafe { read_buffer_list(input_data.cast::<AudioBufferList>(), sample_rate) };
            if let Some(chunk) = chunk {
                let _ = tx.try_send(chunk);
            }
        },
    )
}

fn map_tap_status(status: OSStatus) -> CaptureError {
    if status == 1852797029 || status == -10851 || status == -50 {
        return CaptureError::PermissionDenied(CaptureSource::System);
    }
    CaptureError::Other(format!("CoreAudio process tap failed (status {status})"))
}
