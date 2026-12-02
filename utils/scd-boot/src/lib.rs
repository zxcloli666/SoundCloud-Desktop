pub mod env;
pub mod linux;
pub mod render_mode;
pub mod restart;
mod rpc;
pub mod webview_data;
pub mod zoom;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{Builder, Slice};
use tokio::sync::broadcast;

pub use crate::env::SavedEnv;
pub use crate::linux::{FdSnapshot, NofileResult};
pub use crate::render_mode::{
    RENDER_MODE_KEY, RenderModeBoot, RenderModeSetArgs, RenderModeState, SAFE_RENDER_ARG,
};
pub use crate::restart::RestartPlan;
pub use crate::zoom::ReportDprArgs;

const SHELL_CAPACITY: usize = 32;

pub type SoftwareEnabledCallback = Arc<dyn Fn() + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShellCommand {
    Restart,
    MainDpr(f64),
}

#[derive(Debug)]
pub enum RenderModeError {
    Unsupported,
    Io(io::Error),
}

#[derive(Debug, Clone, Default)]
pub struct BootState {
    pub args: Vec<String>,
    pub saved_env: SavedEnv,
    pub render_mode: RenderModeBoot,
    pub nofile: Option<NofileResult>,
}

impl BootState {
    pub fn init_early(args: Vec<String>) -> Self {
        let mut saved_env = SavedEnv::new();
        linux::apply_gpu_workarounds(&args, &mut saved_env);
        let nofile = linux::raise_nofile_limit();
        Self {
            args,
            saved_env,
            render_mode: RenderModeBoot::default(),
            nofile,
        }
    }

    pub fn apply_render_mode(&mut self, data_dir: &Path) {
        self.render_mode =
            render_mode::apply_before_launch(data_dir, &self.args, &mut self.saved_env);
    }

    pub fn log_deferred(&self) {
        linux::log_nofile_result(self.nofile);
        linux::log_render_env();
    }
}

struct Inner {
    data_dir: PathBuf,
    boot: BootState,
    slice: Slice<RenderModeState>,
    shell_tx: broadcast::Sender<ShellCommand>,
    on_software_enabled: Option<SoftwareEnabledCallback>,
    main_dpr: Mutex<Option<f64>>,
    write_lock: Mutex<()>,
}

#[derive(Clone)]
pub struct BootHandle {
    inner: Arc<Inner>,
}

impl BootHandle {
    pub fn render_mode(&self) -> RenderModeState {
        self.inner.slice.get()
    }

    pub fn slice(&self) -> &Slice<RenderModeState> {
        &self.inner.slice
    }

    pub fn set_software_rendering(
        &self,
        software_rendering: bool,
    ) -> Result<RenderModeState, RenderModeError> {
        if !render_mode::SUPPORTED {
            return Err(RenderModeError::Unsupported);
        }
        let next = {
            let _guard = self
                .inner
                .write_lock
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            render_mode::save_flag_atomic(&self.inner.data_dir, software_rendering)
                .map_err(RenderModeError::Io)?;
            let next =
                render_mode::current_state(&self.inner.data_dir, self.inner.boot.render_mode);
            if self.inner.slice.get() != next {
                self.inner.slice.set(next);
            }
            next
        };
        if software_rendering && let Some(callback) = &self.inner.on_software_enabled {
            callback();
        }
        Ok(next)
    }

    pub fn request_restart(&self) {
        let _ = self.inner.shell_tx.send(ShellCommand::Restart);
    }

    pub fn report_main_dpr(&self, dpr: f64) {
        *self
            .inner
            .main_dpr
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(dpr);
        let _ = self.inner.shell_tx.send(ShellCommand::MainDpr(dpr));
    }

    pub fn main_dpr(&self) -> Option<f64> {
        *self
            .inner
            .main_dpr
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub fn shell_commands(&self) -> broadcast::Receiver<ShellCommand> {
        self.inner.shell_tx.subscribe()
    }

    pub fn saved_env(&self) -> &SavedEnv {
        &self.inner.boot.saved_env
    }

    pub fn launch_args(&self) -> &[String] {
        &self.inner.boot.args
    }

    pub fn restart_plan(&self) -> io::Result<RestartPlan> {
        restart::plan_current(&self.inner.boot.args)
    }

    pub fn spawn_relaunch(&self, plan: &RestartPlan) -> io::Result<()> {
        restart::spawn_relaunch(plan, &self.inner.boot.saved_env)
    }
}

pub fn register(
    app: &mut Builder,
    boot: BootState,
    on_software_enabled: Option<SoftwareEnabledCallback>,
) -> BootHandle {
    let data_dir = app.config().data_dir.clone();
    let initial = render_mode::current_state(&data_dir, boot.render_mode);
    let slice = app.slice(RENDER_MODE_KEY, initial);
    let (shell_tx, _) = broadcast::channel(SHELL_CAPACITY);
    let handle = BootHandle {
        inner: Arc::new(Inner {
            data_dir,
            boot,
            slice,
            shell_tx,
            on_software_enabled,
            main_dpr: Mutex::new(None),
            write_lock: Mutex::new(()),
        }),
    };
    app.provide(handle.clone());
    rpc::register_methods(app);
    handle
}
