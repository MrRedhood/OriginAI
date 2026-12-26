//! Batch API. No caller memory, retained handles, or shared mutable state.
use crate::{Action, Directive, Error, Scenario, World};
use std::panic::catch_unwind;
#[repr(C)]
#[derive(Default)]
pub struct ResultV1 {
    pub status: u32,
    pub day: u32,
    pub living: u32,
    pub accepted: u32,
    pub refused: u32,
    pub state_hash: [u8; 32],
}
#[no_mangle]
pub extern "C" fn originai_abi_version() -> u32 {
    1
}

#[no_mangle]
pub extern "C" fn originai_simulate_v1(
    seed: u64,
    days: u32,
    directive_day: u32,
    founder: u32,
    action: u32,
) -> ResultV1 {
    let outcome = catch_unwind(|| {
        let mut world = World::new(seed, Scenario::FiveFounders);
        if (directive_day, founder, action) != (0, 0, 0) {
            let action = match action {
                1 => Action::Gather,
                2 => Action::Rest,
                _ => return Err(Error::Invalid),
            };
            if directive_day > days {
                return Err(Error::Invalid);
            }
            world.schedule(Directive {
                day: directive_day,
                founder,
                action,
            })?;
        }
        world.advance(days)?;
        Ok(ResultV1 {
            status: 0,
            day: world.day(),
            living: world.living(),
            accepted: world.counts().accepted,
            refused: world.counts().refused,
            state_hash: world.hash()?,
        })
    });
    match outcome {
        Ok(Ok(result)) => result,
        Ok(Err(Error::Invalid)) => ResultV1 {
            status: 1,
            ..Default::default()
        },
        _ => ResultV1 {
            status: 2,
            ..Default::default()
        },
    }
}
