//! sceNpCheckNpReachability on a console whose network clock was never set
//! (offline, or PSN blocked): it answers SCE_RTC_ERROR_NOT_INITIALIZED, no
//! code of its own library. Ghost of Tsushima does not know it and hands it
//! to sceErrorDialogOpen, the CE-108111-2 box on every start. That one code
//! is answered as SCE_NP_ERROR_SIGNED_OUT, which the game takes as offline
//! with no box and the same state. Every other answer passes through.

use super::hook::{save_original, NP_REACHABILITY};
use super::sys::SCE_KERNEL_ERROR_ENOSYS;
use core::ffi::c_int;

const RTC_NOT_INITIALIZED: c_int = 0x80B5_0001u32 as c_int;
const NP_SIGNED_OUT: c_int = 0x8055_0006u32 as c_int;

type ReachabilityFn = unsafe extern "C" fn(c_int, c_int) -> c_int;

/// (request, user).
pub unsafe extern "C" fn check_reachability_emul(request: c_int, user: c_int) -> c_int {
    let Some(orig) = (unsafe { save_original::<ReachabilityFn>(NP_REACHABILITY) }) else {
        return SCE_KERNEL_ERROR_ENOSYS;
    };
    offline(unsafe { orig(request, user) })
}

fn offline(rc: c_int) -> c_int {
    if rc == RTC_NOT_INITIALIZED {
        NP_SIGNED_OUT
    } else {
        rc
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_unset_clock_is_changed() {
        assert_eq!(offline(RTC_NOT_INITIALIZED), NP_SIGNED_OUT);
        assert_eq!(offline(0), 0);
        assert_eq!(offline(0x8055_000Du32 as c_int), 0x8055_000Du32 as c_int);
    }
}
