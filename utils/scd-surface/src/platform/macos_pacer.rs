use std::cell::Cell;
use std::ffi::c_void;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::{DeclaredClass, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::NSView;
use objc2_foundation::{MainThreadMarker, NSObjectProtocol, NSRunLoop, NSRunLoopCommonModes};
use objc2_quartz_core::{CADisplayLink, CAFrameRateRange};

use crate::pacer::TimerPacer;
use crate::types::{SurfaceEvent, SurfaceEventSink};

const TICK_TOLERANCE: Duration = Duration::from_millis(2);

struct LinkIvars {
    deadline: Cell<Option<Instant>>,
    sink: SurfaceEventSink,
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
                let _ = (self.ivars().sink)(SurfaceEvent::FrameTick);
            }
        }
    }
);

impl DisplayLinkTarget {
    fn new(sink: SurfaceEventSink, mtm: MainThreadMarker) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(LinkIvars {
            deadline: Cell::new(None),
            sink,
        });
        unsafe { msg_send![super(this), init] }
    }
}

struct CvState {
    deadline: Option<Instant>,
    sink: SurfaceEventSink,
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
            Some(Arc::clone(&guard.sink))
        } else {
            None
        }
    } else {
        None
    };
    if let Some(sink) = fire {
        let _ = sink(SurfaceEvent::FrameTick);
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
    Timer(TimerPacer),
}

pub(crate) struct MacFramePacer {
    backend: PacerBackend,
}

impl MacFramePacer {
    pub(crate) fn new(view: &NSView, sink: SurfaceEventSink, mtm: MainThreadMarker) -> Self {
        if std::env::var("SCD_SURFACE_PACER").as_deref() == Ok("timer") {
            return Self {
                backend: PacerBackend::Timer(TimerPacer::new(sink)),
            };
        }
        let sel_dl = sel!(displayLinkWithTarget:selector:);
        if view.respondsToSelector(sel_dl) {
            let target = DisplayLinkTarget::new(sink, mtm);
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
            sink,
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
            PacerBackend::Timer(_) => "timer",
        }
    }

    pub(crate) fn rebind(&mut self, view: &NSView) {
        if let PacerBackend::Ca {
            link,
            target,
            last_fps,
        } = &mut self.backend
        {
            let pending = target.ivars().deadline.get();
            let fps = *last_fps;
            link.setPaused(true);
            link.invalidate();
            let next_link =
                unsafe { view.displayLinkWithTarget_selector(target, sel!(onDisplayLinkTick:)) };
            let run_loop = NSRunLoop::mainRunLoop();
            unsafe {
                next_link.addToRunLoop_forMode(&run_loop, NSRunLoopCommonModes);
            }
            if fps > 0.5 {
                next_link.setPreferredFrameRateRange(CAFrameRateRange::new(
                    fps.min(30.0),
                    fps,
                    fps,
                ));
            }
            next_link.setPaused(pending.is_none());
            *link = next_link;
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
            PacerBackend::Timer(pacer) => pacer.set_deadline(next_deadline),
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
            PacerBackend::Timer(_) => {}
        }
    }
}
