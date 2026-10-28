//! The Apple playground's AppKit app, made from Rust through `rydshift::apple`: a window whose
//! button counts its clicks into a label and whose field's text another label greets, through the
//! field's delegate, and an application delegate that ends the app when its last window closes.
//! The app's `main.swift` calls `launch` on the main thread, and its UI tests find the controls by
//! their identifiers.

use rydshift::apple::actions::appkit::on_action;
use rydshift::apple::appkit::{
    AnyNsApplicationDelegate, AnyNsTextFieldDelegate, NsApplication, NsApplicationActivationPolicy,
    NsApplicationDelegate, NsButton, NsTextField, NsTextFieldDelegate,
    NsUserInterfaceItemIdentifier, NsView, NsWindow, NsWindowBackingStoreType, NsWindowStyleMask,
};
use rydshift::apple::core_graphics::{CgPoint, CgRect, CgSize};
use rydshift::apple::foundation::Notification;
use rydshift::apple::host::{MainThread, Platform};

/// A rectangle measured from its superview's bottom left corner, as AppKit measures.
fn rect(x: f64, y: f64, width: f64, height: f64) -> CgRect {
    CgRect {
        origin: CgPoint { x, y },
        size: CgSize { width, height },
    }
}

/// Places `view` at `frame` in `content`, found by `identifier`.
fn placed(content: &NsView, view: &NsView, frame: CgRect, platform: Platform, identifier: &str) {
    view.set_frame(frame);
    view.set_identifier(Some(&NsUserInterfaceItemIdentifier::new(
        platform, identifier,
    )));
    content.add_subview(view);
}

/// The application's delegate: the app ends once its last window closes.
struct Ending;

impl NsApplicationDelegate for Ending {
    fn application_should_terminate_after_last_window_closed(
        &self,
        main: MainThread,
        sender: NsApplication,
    ) -> bool {
        let _ = (main, sender);
        true
    }
}

/// The field's delegate: each change of its text is greeted.
struct Greeter {
    field: NsTextField,
    greeting: NsTextField,
}

impl NsTextFieldDelegate for Greeter {
    fn control_text_did_change(&self, main: MainThread, obj: Notification) {
        let _ = (main, obj);
        let name = self.field.as_ns_control().string_value();
        self.greeting
            .as_ns_control()
            .set_string_value(&format!("Hello, {name}"));
    }
}

/// Opens the window and runs the application until it terminates.
pub fn launch(main: MainThread) {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let application = NsApplication::shared(main);
    if !application.set_activation_policy(NsApplicationActivationPolicy::REGULAR) {
        eprintln!("AppKit refused to make the playground a regular application");
    }
    let ending = AnyNsApplicationDelegate::new(main, Ending);
    application.set_delegate(Some(&ending));

    let window = NsWindow::with_content_rect_style_mask_backing_defer(
        main,
        rect(0.0, 0.0, 320.0, 200.0),
        NsWindowStyleMask::TITLED | NsWindowStyleMask::CLOSABLE,
        NsWindowBackingStoreType::BUFFERED,
        false,
    );
    // The window is the program's to keep: AppKit would release it as it closes as well.
    window.set_is_released_when_closed(false);
    window.set_title("Counter");
    let Some(content) = window.content_view() else {
        return;
    };

    let greeting = NsTextField::with_label_with_string(main, "Hello, ");
    placed(
        &content,
        &greeting.as_ns_view(),
        rect(20.0, 150.0, 280.0, 24.0),
        platform,
        "greeting",
    );
    let field = NsTextField::with_string(main, "");
    placed(
        &content,
        &field.as_ns_view(),
        rect(20.0, 112.0, 280.0, 24.0),
        platform,
        "name",
    );
    let greeter = AnyNsTextFieldDelegate::new(
        main,
        Greeter {
            field: field.clone(),
            greeting,
        },
    );
    field.set_delegate(Some(&greeter));

    let label = NsTextField::with_label_with_string(main, "Count: 0");
    placed(
        &content,
        &label.as_ns_view(),
        rect(20.0, 70.0, 280.0, 24.0),
        platform,
        "count",
    );
    let button = NsButton::new(main);
    button.set_title("Increment");
    placed(
        &content,
        &button.as_ns_view(),
        rect(20.0, 24.0, 140.0, 32.0),
        platform,
        "increment",
    );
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
