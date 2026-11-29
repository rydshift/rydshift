//! The Apple testground's UIKit app, made from Rust through `rydshift::apple`, on iOS and Mac
//! Catalyst: each scene's window has a button that counts its taps into a label and a field whose
//! text another label greets once it is submitted, through the field's delegate. The app's `main.swift` calls `launch`
//! on the main thread, and its UI tests find the controls by their identifiers.

use rydshift::apple::actions::uikit::{Action, on_action};
use rydshift::apple::application::run;
use rydshift::apple::core_graphics::{CgPoint, CgRect, CgSize};
use rydshift::apple::host::MainThread;
use rydshift::apple::uikit::{
    AnyUiTextFieldDelegate, UiButton, UiButtonButtonType, UiControlState, UiLabel, UiTextField,
    UiTextFieldBorderStyle, UiTextFieldDelegate, UiView, UiViewController, UiWindow,
};

/// A rectangle measured from its superview's top left corner, as UIKit measures.
fn rect(x: f64, y: f64, width: f64, height: f64) -> CgRect {
    CgRect {
        origin: CgPoint { x, y },
        size: CgSize { width, height },
    }
}

/// Places `view` at `frame` in `content`, found by `identifier`.
fn placed(content: &UiView, view: &UiView, frame: CgRect, identifier: &str) {
    view.set_frame(frame);
    view.set_accessibility_identifier(Some(identifier));
    content.add_subview(view);
}

/// The field's delegate: the text it is given is greeted once it is submitted with Return.
struct Greeter {
    greeting: UiLabel,
}

impl UiTextFieldDelegate for Greeter {
    fn text_field_should_return(&self, main: MainThread, text_field: UiTextField) -> bool {
        let _ = main;
        let name = text_field.text().unwrap_or_default();
        self.greeting.set_text(Some(&format!("Hello, {name}")));
        true
    }
}

/// Runs the app, each scene's window made by Rust.
pub fn launch(main: MainThread) {
    // What each scene's window needs for as long as the app runs: the button's action and the
    // field's delegate, which UIKit holds weakly.
    let mut scenes: Vec<(Action, AnyUiTextFieldDelegate)> = Vec::new();
    run(
        main,
        Box::new(move |scene| {
            let window = UiWindow::with_window_scene(main, &scene);
            // A scene's title is what Mac Catalyst titles its window.
            scene.as_ui_scene().set_title(Some("Counter"));
            let controller = UiViewController::new(main);
            let Some(content) = controller.view() else {
                eprintln!("UIKit made a view controller with no view");
                return window;
            };

            let label = UiLabel::new(main);
            label.set_text(Some("Count: 0"));
            placed(
                &content,
                &label.as_ui_view(),
                rect(20.0, 80.0, 280.0, 32.0),
                "count",
            );
            let button = UiButton::with_type(main, UiButtonButtonType::SYSTEM);
            button.set_title(Some("Increment"), UiControlState::NORMAL);
            placed(
                &content,
                &button.as_ui_view(),
                rect(20.0, 120.0, 140.0, 44.0),
                "increment",
            );
            let mut count = 0;
            let shown = label.clone();
            let counting = on_action(
                &button.as_ui_control(),
                main,
                Box::new(move || {
                    count += 1;
                    shown.set_text(Some(&format!("Count: {count}")));
                }),
            );

            let field = UiTextField::new(main);
            field.set_border_style(UiTextFieldBorderStyle::ROUNDED_RECT);
            placed(
                &content,
                &field.as_ui_view(),
                rect(20.0, 180.0, 280.0, 36.0),
                "name",
            );
            let greeting = UiLabel::new(main);
            greeting.set_text(Some("Hello, "));
            placed(
                &content,
                &greeting.as_ui_view(),
                rect(20.0, 224.0, 280.0, 32.0),
                "greeting",
            );
            let greeter = AnyUiTextFieldDelegate::new(main, Greeter { greeting });
            field.set_delegate(Some(&greeter));

            scenes.push((counting, greeter));
            window.set_root_view_controller(Some(&controller));
            window.make_key_and_visible();
            window
        }),
    );
}
