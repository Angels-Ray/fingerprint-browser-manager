pub mod config;
pub mod extensions;
pub mod profiles;

use std::sync::{Arc, Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::store::fs_store::FsStore;

pub(crate) type SharedStore = Arc<Mutex<FsStore>>;

pub(crate) fn lock_store<'a>(store: &'a SharedStore) -> Result<MutexGuard<'a, FsStore>, String> {
    Ok(store
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()))
}

pub(crate) fn lock_lifecycle<'a>(
    lifecycle: &'a Arc<Mutex<()>>,
) -> Result<MutexGuard<'a, ()>, String> {
    Ok(lifecycle
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()))
}

pub(crate) fn read_extension_lock(lock: &RwLock<()>) -> RwLockReadGuard<'_, ()> {
    lock.read().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub(crate) fn write_extension_lock(lock: &RwLock<()>) -> RwLockWriteGuard<'_, ()> {
    lock.write().unwrap_or_else(|poisoned| poisoned.into_inner())
}
