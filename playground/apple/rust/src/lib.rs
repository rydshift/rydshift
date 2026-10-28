//! The Apple playground's AppKit app: a window whose button counts its clicks into a label, made
//! from Rust through `rydshift::apple`. The app's `main.swift` calls `launch` on the main thread,
//! and its UI test finds the controls by their identifiers.

use rydshift::apple::actions::appkit::on_action;
use rydshift::apple::appkit::{
    NsApplication, NsApplicationActivationPolicy, NsButton, NsTextField,
    NsUserInterfaceItemIdentifier, NsWindow, NsWindowBackingStoreType, NsWindowStyleMask,
};
use rydshift::apple::core_graphics::{CgPoint, CgRect, CgSize};
use rydshift::apple::host::{MainThread, Platform};

/// A rectangle measured from its superview's bottom left corner, as AppKit measures.
fn rect(x: f64, y: f64, width: f64, height: f64) -> CgRect {
    CgRect {
        origin: CgPoint { x, y },
        size: CgSize { width, height },
    }
}

/// Opens the window and runs the application until it terminates.
pub fn launch(main: MainThread) {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let application = NsApplication::shared(main);
    if !application.set_activation_policy(NsApplicationActivationPolicy::Regular) {
        eprintln!("AppKit refused to make the playground a regular application");
    }
    let window = NsWindow::with_content_rect_style_mask_backing_defer(
        main,
        rect(0.0, 0.0, 320.0, 140.0),
        &NsWindowStyleMask::titled(main),
        NsWindowBackingStoreType::Buffered,
        false,
    );
    window.set_title("Counter");

    let label = NsTextField::with_label_with_string(main, "Count: 0");
    let label_view = label.as_ns_view();
    label_view.set_frame(rect(20.0, 84.0, 280.0, 24.0));
    label_view.set_identifier(Some(&NsUserInterfaceItemIdentifier::new(
        platform, "count",
    )));

    let button = NsButton::new(main);
    button.set_title("Increment");
    let button_view = button.as_ns_view();
    button_view.set_frame(rect(20.0, 28.0, 140.0, 32.0));
    button_view.set_identifier(Some(&NsUserInterfaceItemIdentifier::new(
        platform, "increment",
    )));

    let Some(content) = window.content_view() else {
        return;
    };
    content.add_subview(&label_view);
    content.add_subview(&button_view);

    let shown = label.as_ns_control();
    let mut count = 0;
    let _counting = on_action(
        &button.as_ns_control(),
        main,
        Box::new(move || {
            count += 1;
            shown.set_string_value(&format!("Count: {count}"));
        }),
    );

    window.center();
    window.make_key_and_order_front(None);
    application.activate();
    application.run();
}
