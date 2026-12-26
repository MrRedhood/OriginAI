use super::{Action, Error};

unsafe extern "C" {
    fn originai_decide_v1(reserve: u32, need: u32, initiative: u32, roll: u32, request: u32)
        -> u32;
}
pub(super) fn choose(
    reserve: u32,
    need: u32,
    initiative: u32,
    roll: u32,
    order: Option<Action>,
) -> Result<Action, Error> {
    let request = match order {
        None => 0,
        Some(Action::Gather) => 1,
        Some(Action::Rest) => 2,
    };
    // SAFETY: native/decision.h declares five uint32_t values and a uint32_t
    // result. No pointers or callbacks. The implementation is noexcept.
    let raw = unsafe { originai_decide_v1(reserve, need, initiative, roll, request) };
    decode(raw, reserve, need)
}
fn decode(raw: u32, reserve: u32, need: u32) -> Result<Action, Error> {
    match raw {
        1 => Ok(Action::Gather),
        2 if reserve >= 5 && need == 0 => Ok(Action::Rest),
        _ => Err(Error::Module),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_untrusted_results() {
        for bad in [0, 3, u32::MAX] {
            assert_eq!(decode(bad, 5, 0), Err(Error::Module));
        }
        assert_eq!(decode(2, 4, 0), Err(Error::Module));
        assert_eq!(decode(2, 10, 1), Err(Error::Module));
    }
    #[test]
    fn native_bounds_and_autonomy() {
        assert_eq!(choose(11, 0, 0, 0, None), Err(Error::Module));
        assert_eq!(choose(5, 0, 50, 55, None), Ok(Action::Rest));
        assert_eq!(
            choose(5, 0, 50, 55, Some(Action::Gather)),
            Ok(Action::Gather)
        );
        assert_eq!(choose(0, 0, 50, 99, Some(Action::Rest)), Ok(Action::Gather));
    }
}
