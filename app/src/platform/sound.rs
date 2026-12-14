//! A short alert tone for outage and recovery.
//!
//! Windows can make one without any audio crate: `Beep()` in kernel32 plays a square
//! wave through the default speaker for as long as it is asked to. Linux and macOS
//! have no equivalent every desktop ships, and a full audio stack for one tone would
//! be more than the feature deserves — so on those systems this says "not possible"
//! and the settings screen shows why instead of a switch that quietly does nothing.

/// Whether this system can play an alert tone at all. The settings screen uses this to
/// explain a "no" instead of showing a switch that cannot be satisfied — the honest
/// message on Linux and macOS is "not supported here", not "the beep failed".
pub fn is_supported() -> bool {
    cfg!(windows)
}

/// Start one short alert tone. The tone runs on its own thread: `Beep` blocks for as
/// long as it is asked to, and this is called from the window's frame pass, where a
/// stall would drop frames. There is no answer to hand back — whether the speaker
/// sounded is not something the caller can wait for, and nothing in the app needs to
/// know. On a system with no mechanism this does nothing at all.
pub fn play() {
    #[cfg(windows)]
    {
        // 750 Hz for 250 ms: the classic alert tone, short enough that a streak of
        // failures does not turn into a noise complaint. `Beep` comes from windows-sys;
        // it is an `extern "system"` fn, so the call needs an `unsafe` block. The only
        // preconditions are two plain integers — no pointers, nothing to dangle — and
        // the function itself cannot panic; at worst the tone simply does not sound.
        use windows_sys::Win32::System::Diagnostics::Debug::Beep;
        std::thread::spawn(|| unsafe {
            Beep(750, 250);
        });
    }
}
