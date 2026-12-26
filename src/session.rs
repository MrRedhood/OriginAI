//! Caller-owned, noncopyable storage. No borrowed address survives a call.
use crate::{Action, Directive, Error, Scenario, World};
use std::{ffi::c_void, mem, panic::catch_unwind};

const _: () = assert!(mem::size_of::<World>() <= 1024 && mem::align_of::<World>() <= 8);
#[repr(C)]
#[derive(Default)]
pub struct ResultV2 {
    pub status: u32,
    pub day: u32,
    pub advanced: u32,
    pub pending: u32,
    pub living: u32,
    pub written: u32,
    pub state_hash: [u8; 32],
}
fn guarded(f: impl FnOnce() -> Result<ResultV2, Error> + std::panic::UnwindSafe) -> ResultV2 {
    match catch_unwind(f) {
        Ok(Ok(r)) => r,
        Ok(Err(Error::Invalid | Error::ReplayMismatch | Error::Persistence)) => ResultV2 {
            status: 1,
            ..Default::default()
        },
        _ => ResultV2 {
            status: 2,
            ..Default::default()
        },
    }
}
fn slot(p: *mut c_void) -> Result<*mut World, Error> {
    let w = p.cast::<World>();
    if w.is_null() || !w.is_aligned() {
        return Err(Error::Invalid);
    }
    Ok(w)
}
fn summary(w: &World) -> Result<ResultV2, Error> {
    Ok(ResultV2 {
        day: w.day(),
        pending: w.society().ok_or(Error::Invalid)?.pending,
        living: w.living(),
        state_hash: w.hash()?,
        ..Default::default()
    })
}

/// # Safety
/// Provide exclusive, uninitialized OriginAISessionV2 storage. Never copy a live session.
#[no_mangle]
pub unsafe extern "C" fn originai_init_v2(storage: *mut c_void, seed: u64) -> ResultV2 {
    guarded(|| {
        let world = World::autonomous(seed, Scenario::FiveFounders);
        let result = summary(&world)?;
        // SAFETY: storage is fresh and caller guarantees size.
        unsafe { slot(storage)?.write(world) };
        Ok(result)
    })
}
/// # Safety
/// Storage must be live and exclusively borrowed for the duration of this call.
#[no_mangle]
pub unsafe extern "C" fn originai_order_v2(
    storage: *mut c_void,
    day: u32,
    founder: u32,
    action: u32,
) -> ResultV2 {
    guarded(|| {
        let action = match action {
            1 => Action::Gather,
            2 => Action::Rest,
            _ => return Err(Error::Invalid),
        };
        // SAFETY: caller owns one initialized session.
        let world = unsafe { &mut *slot(storage)? };
        world.schedule(Directive {
            day,
            founder,
            action,
        })?;
        summary(world)
    })
}
/// # Safety
/// Storage must be live and exclusively borrowed for the duration of this call.
#[no_mangle]
pub unsafe extern "C" fn originai_advance_v2(
    storage: *mut c_void,
    days: u32,
    budget: u32,
) -> ResultV2 {
    guarded(|| {
        // SAFETY: caller owns one initialized session.
        let world = unsafe { &mut *slot(storage)? };
        let progress = world.advance_budgeted(days, budget)?;
        Ok(ResultV2 {
            advanced: progress.advanced,
            ..summary(world)?
        })
    })
}
/// # Safety
/// Storage must be live. Buffer must be writable for capacity bytes and disjoint from storage.
#[no_mangle]
pub unsafe extern "C" fn originai_save_v2(
    storage: *mut c_void,
    buffer: *mut u8,
    capacity: u32,
) -> ResultV2 {
    guarded(|| {
        // SAFETY: caller guarantees a valid session throughout.
        let world = unsafe { &*slot(storage)? };
        let bytes = world.to_json()?;
        if buffer.is_null() || bytes.len() > capacity as usize {
            return Err(Error::Invalid);
        }
        // SAFETY: the contract guarantees sufficient disjoint output.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), buffer, bytes.len()) };
        Ok(ResultV2 {
            written: bytes.len() as u32,
            ..summary(world)?
        })
    })
}
/// # Safety
/// Storage must be fresh. Input must be readable for length bytes and disjoint from storage.
#[no_mangle]
pub unsafe extern "C" fn originai_load_v2(
    storage: *mut c_void,
    buffer: *const u8,
    length: u32,
) -> ResultV2 {
    guarded(|| {
        if buffer.is_null() || length as usize > crate::persistence::MAX_BYTES {
            return Err(Error::Invalid);
        }
        // SAFETY: caller supplies one initialized byte range.
        let bytes = unsafe { std::slice::from_raw_parts(buffer, length as usize) };
        let world = World::from_json(bytes)?;
        let result = summary(&world)?;
        // SAFETY: destination has no live world and is large enough.
        unsafe { slot(storage)?.write(world) };
        Ok(result)
    })
}
/// # Safety
/// Pass an exclusive live session exactly once. Reinitialize before reuse.
#[no_mangle]
pub unsafe extern "C" fn originai_close_v2(storage: *mut c_void) -> u32 {
    guarded(|| {
        // SAFETY: live and uniquely owned by contract.
        unsafe { slot(storage)?.drop_in_place() };
        Ok(ResultV2::default())
    })
    .status
}
