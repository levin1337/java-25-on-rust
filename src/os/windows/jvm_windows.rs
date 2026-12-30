//! Port of OpenJDK 25 HotSpot `os/windows/jvm_windows.cpp`.
//!
//! Windows JVM signal registration (`JVM_RegisterSignal`, `JVM_RaiseSignal`)
//! and `JVM_GetThreadInterruptEvent`.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};

use super::os_windows::{OsWin32, SignalHandler};

pub const SIGINT: i32 = 2;
pub const SIGFPE: i32 = 8;
pub const SIGTERM: i32 = 15;
pub const SIGBREAK: i32 = 21;
pub const SHUTDOWN1_SIGNAL: i32 = SIGINT;
pub const SHUTDOWN2_SIGNAL: i32 = SIGTERM;

pub static REDUCE_SIGNAL_USAGE: AtomicBool = AtomicBool::new(false);

unsafe extern "C" {
    fn raise(sig: i32) -> i32;
}

/// Mirrors `JVM_GetThreadInterruptEvent()` (`jvm_windows.cpp`).
pub fn jvm_get_thread_interrupt_event(interrupt_event: *mut c_void) -> *mut c_void {
    interrupt_event
}

/// Mirrors `JVM_RegisterSignal(jint sig, void* handler)` (`jvm_windows.cpp`).
///
/// Returns `(-1isize) as *mut c_void` if the signal is reserved by the VM,
/// `(2usize) as *mut c_void` if the previous handler was the JVM's user handler,
/// or the previous raw handler pointer otherwise.
pub fn jvm_register_signal(sig: i32, handler: *mut c_void) -> *mut c_void {
    let reduce = REDUCE_SIGNAL_USAGE.load(Ordering::Relaxed);
    match sig {
        SIGFPE => return (-1isize) as *mut c_void,
        SIGBREAK if !reduce => return (-1isize) as *mut c_void,
        SHUTDOWN1_SIGNAL | SHUTDOWN2_SIGNAL if reduce => return (-1isize) as *mut c_void,
        _ => {}
    }

    let new_handler: Option<SignalHandler> = if handler as usize == 2 {
        Some(OsWin32::user_handler_fn())
    } else if handler.is_null() {
        None
    } else {
        Some(unsafe { std::mem::transmute::<*mut c_void, SignalHandler>(handler) })
    };

    let old = OsWin32::install_signal_handler(sig, new_handler);
    if old == OsWin32::user_handler() {
        2usize as *mut c_void
    } else {
        old
    }
}

/// Mirrors `JVM_RaiseSignal(jint sig)` (`jvm_windows.cpp`).
pub fn jvm_raise_signal(sig: i32) -> bool {
    if REDUCE_SIGNAL_USAGE.load(Ordering::Relaxed)
        && (sig == SHUTDOWN1_SIGNAL || sig == SHUTDOWN2_SIGNAL || sig == SIGBREAK)
    {
        return false;
    }
    unsafe {
        raise(sig);
    }
    true
}
