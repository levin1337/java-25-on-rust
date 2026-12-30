/*
 * Port of OpenJDK 25 HotSpot ThreadWXSetters (share/runtime/threadWXSetters.inline.hpp)
 *
 * W^X (Write XOR Execute) JIT memory protection mode toggling guard
 * (`WXMode::WXWrite` / `WXMode::WXExec`) for platforms enforcing W^X (e.g. macOS/aarch64).
 */

use std::cell::Cell;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WXMode {
    WXWrite,
    WXExec,
}

thread_local! {
    static CURRENT_WX_MODE: Cell<WXMode> = const { Cell::new(WXMode::WXExec) };
}

/// RAII guard switching the current thread's W^X mode and restoring it on drop.
pub struct ThreadWXEnable {
    previous: WXMode,
}

impl ThreadWXEnable {
    pub fn new(new_mode: WXMode) -> Self {
        let previous = CURRENT_WX_MODE.with(|m| {
            let prev = m.get();
            m.set(new_mode);
            prev
        });
        Self { previous }
    }

    pub fn current_mode() -> WXMode {
        CURRENT_WX_MODE.with(|m| m.get())
    }
}

impl Drop for ThreadWXEnable {
    fn drop(&mut self) {
        CURRENT_WX_MODE.with(|m| m.set(self.previous));
    }
}
