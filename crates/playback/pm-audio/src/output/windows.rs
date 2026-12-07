//! Windows: joining COM's multithreaded apartment for the audio thread's life.

/// Holds the calling thread in COM's multithreaded apartment while it lives. Mirrors
/// KaraokeMachine's `km-audio` `level::platform::Com`, held for the thread's life instead of
/// one call.
pub(super) struct Mta {
    /// Whether this guard's own call joined, and so has to leave.
    joined: bool,
}

impl Mta {
    /// Joins the calling thread to the multithreaded apartment. A thread already joined to
    /// either apartment stays as it is, and this guard then leaves nothing on drop.
    #[expect(
        unsafe_code,
        reason = "CoInitializeEx has no safe wrapper and must run on the calling thread"
    )]
    pub(super) fn enter() -> Self {
        use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
        // SAFETY: takes no pointer this code owns. A thread already joined answers
        // RPC_E_CHANGED_MODE or S_FALSE; the result decides whether to leave, so this pairs
        // its own call and no other.
        let result = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if result.is_err() {
            tracing::warn!("audio thread kept its COM apartment: {result:?}");
        }
        Self {
            joined: result.is_ok(),
        }
    }
}

impl Drop for Mta {
    #[expect(
        unsafe_code,
        reason = "CoUninitialize balances the CoInitializeEx above and has no safe wrapper"
    )]
    fn drop(&mut self) {
        if self.joined {
            // SAFETY: reached only when this guard's own `CoInitializeEx` succeeded, on the
            // thread that made it (the guard is not `Send`: it lives on that thread's stack),
            // after the stream and every COM object cpal made on it have been dropped.
            unsafe { windows::Win32::System::Com::CoUninitialize() };
        }
    }
}
