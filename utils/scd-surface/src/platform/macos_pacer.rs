use std::cell::Cell;
use std::ffi::c_void;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::{DeclaredClass, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::NSView;
use objc2_foundation::{MainThreadMarker, NSObjectProtocol, NSRunLoop, NSRunLoopCommonModes};
use objc2_quartz_core::{CADisplayLink, CAFrameRateRange};
use tao::event_loop::EventLoopProxy;

use crate::types::SurfaceEvent;

const TICK_TOLERANCE: Duration = Duration::from_millis(2);

struct LinkIvars {
    deadline: Cell<Option<Instant>>,
    proxy: EventLoopProxy<SurfaceEvent>,
}

define_class!(
    #[unsafe(super(objc2::runtime::NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = LinkIvars]
    #[name = "ScdDisplayLinkTarget"]
    struct DisplayLinkTarget;

    impl DisplayLinkTarget {
        #[unsafe(method(onDisplayLinkTick:))]
        fn on_display_link_tick(&self, _link: &CADisplayLink) {
            let Some(at) = self.ivars().deadline.get() else {
                return;
            };
            if Instant::now() + TICK_TOLERANCE >= at {
                self.ivars().deadline.set(None);
                let _ = self.ivars().proxy.send_event(SurfaceEvent::FrameTick);
            }
        }
    }
);

impl DisplayLinkTarget {
    fn new(proxy: EventLoopProxy<SurfaceEvent>, mtm: MainThreadMarker) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(LinkIvars {
            deadline: Cell::new(None),
            proxy,
        });
        unsafe { msg_send![super(this), init] }
    }
}

struct CvState {
    deadline: Option<Instant>,
    proxy: EventLoopProxy<SurfaceEvent>,
}

#[link(name = "CoreVideo", kind = "framework")]
unsafe extern "C" {
    fn CVDisplayLinkCreateWithActiveCGDisplays(out: *mut *mut c_void) -> i32;
    fn CVDisplayLinkSetOutputCallback(
        link: *mut c_void,
        cb: unsafe extern "C" fn(
            *mut c_void,
            *const c_void,
            *const c_void,
            u64,
            *mut u64,
            *mut c_void,
        ) -> i32,
        user_info: *mut c_void,
    ) -> i32;
    fn CVDisplayLinkStart(link: *mut c_void) -> i32;
    fn CVDisplayLinkStop(link: *mut c_void) -> i32;
    fn CVDisplayLinkRelease(link: *mut c_void);
}

unsafe extern "C" fn cv_callback(
    _link: *mut c_void,
    _now: *const c_void,
    _output_time: *const c_void,
    _flags_in: u64,
    _flags_out: *mut u64,
    user_info: *mut c_void,
) -> i32 {
    if user_info.is_null() {
        return 0;
    }
    let state = unsafe { &*(user_info as *const Mutex<CvState>) };
    let fire = if let Ok(mut guard) = state.lock() {
        if let Some(at) = guard.deadline
            && Instant::now() + TICK_TOLERANCE >= at
        {
            guard.deadline = None;
            Some(guard.proxy.clone())
        } else {
            None
        }
    } else {
        None
    };
    if let Some(proxy) = fire {
        let _ = proxy.send_event(SurfaceEvent::FrameTick);
    }
    0
}

enum PacerBackend {
    Ca {
        link: Retained<CADisplayLink>,
        target: Retained<DisplayLinkTarget>,
        last_fps: f32,
    },
    Cv {
        link: *mut c_void,
        state: Arc<Mutex<CvState>>,
        raw_state: *const Mutex<CvState>,
        running: bool,
    },
}

pub(crate) struct MacFramePacer {
    backend: PacerBackend,
}

impl MacFramePacer {
    pub(crate) fn new(
        view: &NSView,
        proxy: EventLoopProxy<SurfaceEvent>,
        mtm: MainThreadMarker,
    ) -> Self {
        let sel_dl = sel!(displayLinkWithTarget:selector:);
        if view.respondsToSelector(sel_dl) {
            let target = DisplayLinkTarget::new(proxy, mtm);
            let link =
                unsafe { view.displayLinkWithTarget_selector(&target, sel!(onDisplayLinkTick:)) };
            link.setPaused(true);
            let run_loop = NSRunLoop::mainRunLoop();
            unsafe {
                link.addToRunLoop_forMode(&run_loop, NSRunLoopCommonModes);
            }
            return Self {
                backend: PacerBackend::Ca {
                    link,
                    target,
                    last_fps: 0.0,
                },
            };
        }
        let mut raw_link: *mut c_void = std::ptr::null_mut();
        let state = Arc::new(Mutex::new(CvState {
            deadline: None,
            proxy,
        }));
        let raw_state = Arc::into_raw(Arc::clone(&state));
        unsafe {
            if CVDisplayLinkCreateWithActiveCGDisplays(&mut raw_link) == 0 && !raw_link.is_null() {
                CVDisplayLinkSetOutputCallback(raw_link, cv_callback, raw_state as *mut c_void);
            }
        }
        Self {
            backend: PacerBackend::Cv {
                link: raw_link,
                state,
                raw_state,
                running: false,
            },
        }
    }

    pub(crate) fn pacer_name(&self) -> &'static str {
        match &self.backend {
            PacerBackend::Ca { .. } => "macos-cadisplaylink",
            PacerBackend::Cv { .. } => "macos-cvdisplaylink",
        }
    }

    pub(crate) fn set_pacing(&mut self, next_deadline: Option<Instant>, max_fps: Option<f32>) {
        match &mut self.backend {
            PacerBackend::Ca {
                link,
                target,
                last_fps,
            } => {
                target.ivars().deadline.set(next_deadline);
                if next_deadline.is_some() {
                    let fps = max_fps.unwrap_or(60.0).clamp(1.0, 120.0);
                    if (*last_fps - fps).abs() > 0.5 {
                        link.setPreferredFrameRateRange(CAFrameRateRange::new(
                            fps.min(30.0),
                            fps,
                            fps,
                        ));
                        *last_fps = fps;
                    }
                    if link.isPaused() {
                        link.setPaused(false);
                    }
                } else if !link.isPaused() {
                    link.setPaused(true);
                }
            }
            PacerBackend::Cv {
                link,
                state,
                running,
                ..
            } => {
                if let Ok(mut guard) = state.lock() {
                    guard.deadline = next_deadline;
                }
                if !link.is_null() {
                    if next_deadline.is_some() && !*running {
                        unsafe {
                            CVDisplayLinkStart(*link);
                        }
                        *running = true;
                    } else if next_deadline.is_none() && *running {
                        unsafe {
                            CVDisplayLinkStop(*link);
                        }
                        *running = false;
                    }
                }
            }
        }
    }
}

impl Drop for MacFramePacer {
    fn drop(&mut self) {
        match &mut self.backend {
            PacerBackend::Ca { link, target, .. } => {
                target.ivars().deadline.set(None);
                link.setPaused(true);
                link.invalidate();
            }
            PacerBackend::Cv {
                link,
                raw_state,
                running,
                ..
            } => {
                if !link.is_null() {
                    if *running {
                        unsafe {
                            CVDisplayLinkStop(*link);
                        }
                    }
                    unsafe {
                        CVDisplayLinkRelease(*link);
                    }
                }
                unsafe {
                    drop(Arc::from_raw(*raw_state));
                }
            }
        }
    }
}
