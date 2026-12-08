use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, sel};
use objc2_app_kit::{NSApplication, NSToolbar, NSView, NSWindow, NSWindowToolbarStyle};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

pub fn install(cc: &eframe::CreationContext) -> Option<f32> {
    let handle = cc.window_handle().ok()?;
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return None;
    };
    let mtm = MainThreadMarker::new()?;
    let view: &NSView = unsafe { appkit.ns_view.cast().as_ref() };
    let window = view.window()?;
    route_quit_to_close(&window, mtm);
    window.setToolbar(Some(&NSToolbar::new(mtm)));
    window.setToolbarStyle(NSWindowToolbarStyle::UnifiedCompact);
    let full = view.frame().size.height;
    let content = window.contentLayoutRect().size.height;
    Some((full - content) as f32)
}

fn route_quit_to_close(window: &NSWindow, mtm: MainThreadMarker) {
    let Some(menu) = NSApplication::sharedApplication(mtm).mainMenu() else {
        return;
    };
    let target: &AnyObject = window;
    for index in 0..menu.numberOfItems() {
        let Some(submenu) = menu.itemAtIndex(index).and_then(|item| item.submenu()) else {
            continue;
        };
        for position in 0..submenu.numberOfItems() {
            if let Some(item) = submenu.itemAtIndex(position)
                && item.action() == Some(sel!(terminate:))
            {
                unsafe {
                    item.setTarget(Some(target));
                    item.setAction(Some(sel!(performClose:)));
                }
            }
        }
    }
}
