//! GPUI can show a window but has no call to hide just one, so this asks AppKit.
use gpui::Window;
use objc2::{msg_send, runtime::AnyObject};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// Returns the hide call. Run it outside a window update: AppKit reports the lost focus
/// synchronously, and GPUI would try to update the window again.
pub fn hide(window: &Window) -> Option<impl FnOnce() + 'static> {
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return None;
    };
    let view = handle.ns_view.as_ptr().cast::<AnyObject>();
    Some(move || {
        // SAFETY: runs on the main thread, and the launcher window lives as long as the app.
        unsafe {
            let window: *mut AnyObject = msg_send![view, window];
            let _: () = msg_send![window, orderOut: std::ptr::null::<AnyObject>()];
        }
    })
}
