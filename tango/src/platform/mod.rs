//! What each system needs of the app: native crash capture, and on macOS,
//! quitting through the window.

pub mod crash;
#[cfg(target_os = "macos")]
pub mod mac_quit;

/// Have this thread's sleeps end when they should.
///
/// macOS lets a sleep run on, to wake for several at once: a game's thread
/// came round 3 ms late, at times 20, and its pictures as unevenly. A
/// thread that says it has a deadline each frame is woken to the tenth of a
/// millisecond.
#[cfg(target_os = "macos")]
pub fn wake_on_time() -> Result<(), i32> {
    // What the thread is to be given, in ms: of each frame, this much time
    // to run, done by this long from when it is woken. (It may take longer,
    // and is then an ordinary thread for a while.)
    const FRAME: (u32, u32, u32) = (16, 5, 12);
    let mut clock = mach2::mach_time::mach_timebase_info { numer: 0, denom: 0 };
    // SAFETY: both calls are given what they are declared to take, which
    // outlives them; the thread is this one.
    let result = unsafe {
        mach2::mach_time::mach_timebase_info(&mut clock);
        let units =
            |ms: u32| (u64::from(ms) * 1_000_000 * u64::from(clock.denom) / u64::from(clock.numer.max(1))) as u32;
        let mut policy = mach2::thread_policy::thread_time_constraint_policy {
            period: units(FRAME.0),
            computation: units(FRAME.1),
            constraint: units(FRAME.2),
            preemptible: 1,
        };
        mach2::thread_policy::thread_policy_set(
            libc::pthread_mach_thread_np(libc::pthread_self()),
            mach2::thread_policy::THREAD_TIME_CONSTRAINT_POLICY,
            &mut policy as *mut _ as mach2::thread_policy::thread_policy_t,
            mach2::thread_policy::THREAD_TIME_CONSTRAINT_POLICY_COUNT,
        )
    };
    match result {
        0 => Ok(()),
        code => Err(code),
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    /// The system takes the deadline as it is given.
    #[test]
    fn a_thread_can_be_woken_on_time() {
        assert_eq!(super::wake_on_time(), Ok(()));
    }
}
