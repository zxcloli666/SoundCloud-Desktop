use std::sync::Arc;

use sc_app_icon::{AppIconDriver, Icon};

use crate::jni_bridge::JniBridge;

pub(crate) struct AndroidAppIconDriver {
    bridge: Arc<JniBridge>,
}

impl AndroidAppIconDriver {
    pub(crate) fn new(bridge: Arc<JniBridge>) -> Self {
        Self { bridge }
    }
}

impl AppIconDriver for AndroidAppIconDriver {
    fn allows_custom(&self) -> bool {
        false
    }

    fn apply(&self, icon: &Icon) -> Result<(), String> {
        let Icon::Preset { id, .. } = icon else {
            return Err("custom launcher icons are not supported on Android".to_owned());
        };
        let applied = self.bridge.apply_app_icon(id)?;
        if applied {
            Ok(())
        } else {
            Err(format!("launcher icon {id} was not applied"))
        }
    }
}
