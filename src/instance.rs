//! Bloqueo de una sola instancia mediante un mutex nombrado de Win32.

use crate::ffi::safe::{close_handle, create_named_mutex};

pub const MUTEX_NAME: &str = "Local\\g360-vdesktop-single-instance";

pub enum Lock {
    AlreadyRunning,
    Acquired(InstanceGuard),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceError {
    MutexUnavailable,
}

pub struct InstanceGuard {
    handle: isize,
}

impl InstanceGuard {
    pub fn new(handle: isize) -> Self {
        Self { handle }
    }
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        if self.handle != 0 {
            close_handle(self.handle);
        }
    }
}

pub fn try_acquire() -> Result<Lock, InstanceError> {
    let name = MUTEX_NAME
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let (handle, already_exists) = create_named_mutex(&name);
    if handle == 0 {
        return Err(InstanceError::MutexUnavailable);
    }
    if already_exists {
        close_handle(handle);
        Ok(Lock::AlreadyRunning)
    } else {
        Ok(Lock::Acquired(InstanceGuard::new(handle)))
    }
}
