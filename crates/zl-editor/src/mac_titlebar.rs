use objc2::MainThreadMarker;
use objc2_app_kit::{NSToolbar, NSView, NSWindowToolbarStyle};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

pub fn install(cc: &eframe::CreationContext) -> Option<f32> {
    let handle = cc.window_handle().ok()?;
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return None;
    };
    let mtm = MainThreadMarker::new()?;
    let view: &NSView = unsafe { appkit.ns_view.cast().as_ref() };
    let window = view.window()?;
    window.setToolbar(Some(&NSToolbar::new(mtm)));
    window.setToolbarStyle(NSWindowToolbarStyle::UnifiedCompact);
    let full = view.frame().size.height;
    let content = window.contentLayoutRect().size.height;
    Some((full - content) as f32)
}
