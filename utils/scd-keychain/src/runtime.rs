use sc_chat::ChatResult;
use sc_chat_runtime::{ResetPlan, Vault};
use tokio::sync::Notify;

use crate::{Keychain, KeychainHandle};

impl Vault for Keychain {
    fn denied(&self) -> bool {
        Keychain::denied(self)
    }

    fn allow(&self) {
        Keychain::allow(self);
    }

    fn refusals(&self) -> &Notify {
        Keychain::refusals(self)
    }

    fn may_fall_back(&self) -> bool {
        Keychain::may_fall_back(self)
    }

    fn fall_back(&self) -> ChatResult<()> {
        Keychain::fall_back(self)
    }

    fn sweep(&self) -> ChatResult<()> {
        Keychain::sweep(self)
    }

    fn wipe(&self) -> ChatResult<()> {
        Keychain::wipe(self)
    }

    fn reset(&self, plan: ResetPlan) -> ChatResult<()> {
        Keychain::reset(self, plan)
    }

    fn reset_lately(&self) -> bool {
        Keychain::reset_lately(self)
    }
}

impl Vault for KeychainHandle {
    fn denied(&self) -> bool {
        KeychainHandle::denied(self)
    }

    fn allow(&self) {
        KeychainHandle::allow(self);
    }

    fn refusals(&self) -> &Notify {
        KeychainHandle::refusals(self)
    }

    fn may_fall_back(&self) -> bool {
        KeychainHandle::may_fall_back(self)
    }

    fn fall_back(&self) -> ChatResult<()> {
        KeychainHandle::fall_back(self)
    }

    fn sweep(&self) -> ChatResult<()> {
        KeychainHandle::sweep(self)
    }

    fn wipe(&self) -> ChatResult<()> {
        KeychainHandle::wipe(self)
    }

    fn reset(&self, plan: ResetPlan) -> ChatResult<()> {
        KeychainHandle::reset(self, plan)
    }

    fn reset_lately(&self) -> bool {
        KeychainHandle::reset_lately(self)
    }
}
