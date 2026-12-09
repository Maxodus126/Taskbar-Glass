//! Out-of-process taskbar guardian.
//!
//! In-process hooks cannot run when taskbarglass is hard-killed (Task Manager "End task",
//! `taskkill /F`, a debugger stop, a fatal fault). The guardian is a second, windowless copy of the
//! same executable that waits on taskbarglass's process handle; the moment taskbarglass exits, it repairs
//! the taskbar from the persisted original state if taskbarglass did not already restore it.

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, DETACHED_PROCESS, INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
};

use super::taskbar;

pub const GUARDIAN_FLAG: &str = "--taskbarglass-guardian";

/// PID of the running guardian (0 = none). Used by `ensure_alive` to respawn a dead guardian.
static GUARDIAN_PID: AtomicU32 = AtomicU32::new(0);
/// When the last spawn attempt happened, to back off if spawning keeps failing.
static LAST_SPAWN: Mutex<Option<Instant>> = Mutex::new(None);
/// Minimum interval between spawn attempts (prevents a busy-loop spawning a guardian every 500 ms
/// when OpenProcess/spawn keeps failing, e.g. under AV/policy).
const SPAWN_BACKOFF: std::time::Duration = std::time::Duration::from_secs(10);

/// Launch the guardian for the current process. Failure is logged, never fatal.
pub fn spawn() {
    // Back off: caller `ensure_alive` runs every ~500 ms, so if spawning keeps failing we must not
    // retry every tick. Only attempt once per SPAWN_BACKOFF.
    let now = Instant::now();
    {
        let mut last = LAST_SPAWN.lock().unwrap();
        if let Some(prev) = *last {
            if now.duration_since(prev) < SPAWN_BACKOFF {
                return;
            }
        }
        *last = Some(now);
    }
    let Ok(exe) = std::env::current_exe() else { return };
    let result = Command::new(exe)
        .arg(GUARDIAN_FLAG)
        .arg(std::process::id().to_string())
        .creation_flags(CREATE_NO_WINDOW.0 | DETACHED_PROCESS.0)
        .spawn();
    match result {
        Ok(child) => {
            GUARDIAN_PID.store(child.id(), Ordering::SeqCst);
        }
        Err(err) => {
            eprintln!("[taskbarglass] could not start taskbar guardian: {err}");
            GUARDIAN_PID.store(0, Ordering::SeqCst);
        }
    }
}

/// Returns true when a guardian process with `pid` is still alive.
#[allow(dead_code)]
pub fn is_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    unsafe {
        match OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            Ok(handle) => {
                let mut code = 0u32;
                let ok = windows::Win32::System::Threading::GetExitCodeProcess(handle, &mut code).is_ok();
                let _ = CloseHandle(handle);
                ok && code == 259 // STILL_ACTIVE
            }
            Err(_) => false,
        }
    }
}

/// Respawn the guardian if it died (e.g. a stray taskkill that hit it). Called periodically from the
/// watcher loop while the main app is alive. Idempotent.
#[allow(dead_code)]
pub fn ensure_alive() {
    if is_alive(GUARDIAN_PID.load(Ordering::SeqCst)) {
        return;
    }
    spawn();
}

/// Guardian entry point: block until `pid` exits, then repair if needed.
pub fn run(pid: u32) {
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else {
            // The watched process is already gone.
            taskbar::repair_from_persisted(pid);
            return;
        };
        let waited = WaitForSingleObject(handle, INFINITE);
        let mut code = 0u32;
        let _ = windows::Win32::System::Threading::GetExitCodeProcess(handle, &mut code);
        let _ = CloseHandle(handle);
        if waited == WAIT_OBJECT_0 {
            // Exit code 0 after a logged quit is normal; anything else is a crash or a hard kill.
            super::exit_log(&format!("guardian: taskbarglass pid {pid} ended with exit code {code:#x}"));
            taskbar::repair_from_persisted(pid);
        }
    }
}
