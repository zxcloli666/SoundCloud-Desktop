use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};

use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString};

use crate::macos_perm::lookup_symbol;
use crate::types::{CaptureError, CaptureSource, PcmChunk};

pub(crate) type AudioObjectID = u32;
pub(crate) type OSStatus = i32;
pub(crate) type AudioDeviceIOProcID = *mut c_void;

pub(crate) type CreateProcessTapFn =
    unsafe extern "C" fn(*mut AnyObject, *mut AudioObjectID) -> OSStatus;
pub(crate) type DestroyProcessTapFn = unsafe extern "C" fn(AudioObjectID) -> OSStatus;

pub(crate) const AUDIO_OBJECT_UNKNOWN: AudioObjectID = 0;
const SCOPE_INPUT: u32 = u32::from_be_bytes(*b"inpt");
const SCOPE_GLOBAL: u32 = u32::from_be_bytes(*b"glob");
const ELEMENT_MAIN: u32 = 0;
const PROP_STREAM_FORMAT: u32 = u32::from_be_bytes(*b"sfmt");
const PROP_TAP_FORMAT: u32 = u32::from_be_bytes(*b"tfmt");

static NEXT_UID: AtomicU64 = AtomicU64::new(1);

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct AudioObjectPropertyAddress {
    pub selector: u32,
    pub scope: u32,
    pub element: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct AudioStreamBasicDescription {
    pub sample_rate: f64,
    pub format_id: u32,
    pub format_flags: u32,
    pub bytes_per_packet: u32,
    pub frames_per_packet: u32,
    pub bytes_per_frame: u32,
    pub channels_per_frame: u32,
    pub bits_per_channel: u32,
    pub reserved: u32,
}

#[repr(C)]
pub(crate) struct AudioBuffer {
    pub number_channels: u32,
    pub data_byte_size: u32,
    pub data: *mut c_void,
}

#[repr(C)]
pub(crate) struct AudioBufferList {
    pub number_buffers: u32,
    pub buffers: [AudioBuffer; 1],
}

#[link(name = "CoreAudio", kind = "framework")]
unsafe extern "C" {
    pub(crate) fn AudioHardwareCreateAggregateDevice(
        description: *const c_void,
        out_device_id: *mut AudioObjectID,
    ) -> OSStatus;
    pub(crate) fn AudioHardwareDestroyAggregateDevice(device_id: AudioObjectID) -> OSStatus;
    pub(crate) fn AudioObjectGetPropertyData(
        object_id: AudioObjectID,
        address: *const AudioObjectPropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        io_data_size: *mut u32,
        out_data: *mut c_void,
    ) -> OSStatus;
    pub(crate) fn AudioDeviceCreateIOProcIDWithBlock(
        out_proc_id: *mut AudioDeviceIOProcID,
        device_id: AudioObjectID,
        dispatch_queue: *mut c_void,
        io_block: *const c_void,
    ) -> OSStatus;
    pub(crate) fn AudioDeviceDestroyIOProcID(
        device_id: AudioObjectID,
        proc_id: AudioDeviceIOProcID,
    ) -> OSStatus;
    pub(crate) fn AudioDeviceStart(
        device_id: AudioObjectID,
        proc_id: AudioDeviceIOProcID,
    ) -> OSStatus;
    pub(crate) fn AudioDeviceStop(
        device_id: AudioObjectID,
        proc_id: AudioDeviceIOProcID,
    ) -> OSStatus;
}

pub(crate) fn resolve_tap_symbols()
-> Result<(CreateProcessTapFn, DestroyProcessTapFn), CaptureError> {
    let create_ptr = unsafe { lookup_symbol(c"AudioHardwareCreateProcessTap") };
    let destroy_ptr = unsafe { lookup_symbol(c"AudioHardwareDestroyProcessTap") };
    if create_ptr.is_null() || destroy_ptr.is_null() {
        return Err(CaptureError::Unsupported(CaptureSource::System));
    }
    let create = unsafe { std::mem::transmute::<*mut c_void, CreateProcessTapFn>(create_ptr) };
    let destroy = unsafe { std::mem::transmute::<*mut c_void, DestroyProcessTapFn>(destroy_ptr) };
    Ok((create, destroy))
}

pub(crate) fn build_tap_description()
-> Result<(Retained<AnyObject>, Retained<NSString>), CaptureError> {
    let cls = AnyClass::get(c"CATapDescription")
        .ok_or(CaptureError::Unsupported(CaptureSource::System))?;
    let empty = NSArray::<AnyObject>::new();
    let desc = unsafe {
        let alloc: *mut AnyObject = msg_send![cls, alloc];
        let raw: *mut AnyObject = msg_send![alloc, initStereoGlobalTapButExcludeProcesses: &*empty];
        Retained::from_raw(raw)
    };
    let desc = desc.ok_or_else(|| CaptureError::Other("failed to init CATapDescription".into()))?;
    unsafe {
        let _: () = msg_send![&*desc, setPrivate: Bool::YES];
        let _: () = msg_send![&*desc, setMuteBehavior: 0isize];
    }
    let uuid_obj: Option<Retained<AnyObject>> = unsafe { msg_send![&*desc, UUID] };
    let uuid_obj =
        uuid_obj.ok_or_else(|| CaptureError::Other("CATapDescription missing UUID".into()))?;
    let uuid_str: Option<Retained<NSString>> = unsafe { msg_send![&*uuid_obj, UUIDString] };
    let uuid_str = uuid_str
        .ok_or_else(|| CaptureError::Other("CATapDescription UUIDString missing".into()))?;
    Ok((desc, uuid_str))
}

pub(crate) fn build_aggregate_dict(
    tap_uuid: &NSString,
) -> Retained<NSDictionary<NSString, AnyObject>> {
    let seq = NEXT_UID.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let agg_uid = NSString::from_str(&format!("com.soundcloud.desktop.recognize.tap.{pid}.{seq}"));
    let agg_name = NSString::from_str("SoundCloud Desktop Recognize Tap");

    let k_uid = NSString::from_str("uid");
    let k_name = NSString::from_str("name");
    let k_private = NSString::from_str("private");
    let k_autostart = NSString::from_str("tapautostart");
    let k_taps = NSString::from_str("taps");
    let k_drift = NSString::from_str("drift");

    let yes = NSNumber::new_bool(true);
    let tap_entry =
        NSDictionary::from_slices(&[&*k_uid, &*k_drift], &[as_any(tap_uuid), as_any(&*yes)]);
    let taps = NSArray::from_slice(&[as_any(&*tap_entry)]);

    NSDictionary::from_slices(
        &[&*k_uid, &*k_name, &*k_private, &*k_autostart, &*k_taps],
        &[
            as_any(&*agg_uid),
            as_any(&*agg_name),
            as_any(&*yes),
            as_any(&*yes),
            as_any(&*taps),
        ],
    )
}

fn as_any<T: objc2::Message>(obj: &T) -> &AnyObject {
    unsafe { &*(obj as *const T).cast::<AnyObject>() }
}

pub(crate) fn query_sample_rate(aggregate_id: AudioObjectID, tap_id: AudioObjectID) -> u32 {
    let fmt = get_asbd(aggregate_id, PROP_STREAM_FORMAT, SCOPE_INPUT)
        .or_else(|| get_asbd(tap_id, PROP_TAP_FORMAT, SCOPE_GLOBAL))
        .unwrap_or_default();
    if fmt.sample_rate.is_finite() && fmt.sample_rate >= 8000.0 {
        fmt.sample_rate.round() as u32
    } else {
        48_000
    }
}

fn get_asbd(
    object_id: AudioObjectID,
    selector: u32,
    scope: u32,
) -> Option<AudioStreamBasicDescription> {
    let addr = AudioObjectPropertyAddress {
        selector,
        scope,
        element: ELEMENT_MAIN,
    };
    let mut asbd = AudioStreamBasicDescription::default();
    let mut size = std::mem::size_of::<AudioStreamBasicDescription>() as u32;
    let status = unsafe {
        AudioObjectGetPropertyData(
            object_id,
            &addr,
            0,
            ptr::null(),
            &mut size,
            (&mut asbd as *mut AudioStreamBasicDescription).cast::<c_void>(),
        )
    };
    (status == 0).then_some(asbd)
}

pub(crate) unsafe fn read_buffer_list(
    list: *const AudioBufferList,
    sample_rate: u32,
) -> Option<PcmChunk> {
    let count = unsafe { (*list).number_buffers } as usize;
    if count == 0 || count > 16 {
        return None;
    }
    let raw_bufs = unsafe { std::slice::from_raw_parts((*list).buffers.as_ptr(), count) };
    let mut views: Vec<(&[f32], u32)> = Vec::with_capacity(count);
    for buf in raw_bufs {
        if buf.data.is_null() || buf.data_byte_size < 4 {
            continue;
        }
        let len = (buf.data_byte_size as usize) / std::mem::size_of::<f32>();
        let slice = unsafe { std::slice::from_raw_parts(buf.data.cast::<f32>(), len) };
        views.push((slice, buf.number_channels.max(1)));
    }
    extract_pcm_buffers(&views, sample_rate)
}

pub(crate) fn extract_pcm_buffers(buffers: &[(&[f32], u32)], sample_rate: u32) -> Option<PcmChunk> {
    if buffers.is_empty() {
        return None;
    }
    if buffers.len() == 1 {
        let (samples, ch) = buffers[0];
        if samples.is_empty() {
            return None;
        }
        return Some(PcmChunk {
            samples: samples.to_vec(),
            sample_rate,
            channels: ch.max(1) as u16,
        });
    }
    let frames = buffers.iter().map(|(s, _)| s.len()).min().unwrap_or(0);
    if frames == 0 {
        return None;
    }
    let channels = buffers.len() as u16;
    let mut interleaved = Vec::with_capacity(frames * buffers.len());
    for i in 0..frames {
        for (plane, _) in buffers {
            interleaved.push(plane[i]);
        }
    }
    Some(PcmChunk {
        samples: interleaved,
        sample_rate,
        channels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_interleaved_single_buffer() {
        let data = [0.25_f32, -0.25, 0.5, -0.5];
        let chunk = extract_pcm_buffers(&[(&data, 2)], 48_000).unwrap();
        assert_eq!(chunk.sample_rate, 48_000);
        assert_eq!(chunk.channels, 2);
        assert_eq!(chunk.samples, data);
    }

    #[test]
    fn interleaves_planar_buffers() {
        let left = [0.1_f32, 0.2, 0.3];
        let right = [-0.1_f32, -0.2, -0.3];
        let chunk = extract_pcm_buffers(&[(&left, 1), (&right, 1)], 44_100).unwrap();
        assert_eq!(chunk.sample_rate, 44_100);
        assert_eq!(chunk.channels, 2);
        assert_eq!(chunk.samples, vec![0.1, -0.1, 0.2, -0.2, 0.3, -0.3]);
    }

    #[test]
    fn returns_none_for_empty_buffers() {
        assert!(extract_pcm_buffers(&[], 48_000).is_none());
        assert!(extract_pcm_buffers(&[(&[], 2)], 48_000).is_none());
    }
}
