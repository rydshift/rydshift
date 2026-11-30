//! The Apple testground's SwiftUI app, made from Rust through `rydshift::apple::swiftui`, on the
//! Mac, iOS and Mac Catalyst: its window counts the presses of a button into a label, shows a
//! toggle's state beside it, greets what is typed into a field, and lists rows that buttons put
//! before the first or take away, each with a toggle of its own that keeps its state as rows move.
//! A future it runs while it is shown counts that it waited, and a button spawns a future that
//! waits, then says so. A label of the platform's own, AppKit's on the Mac and UIKit's elsewhere,
//! shows the count, which SwiftUI updates it with. The state is SwiftUI's, which keeps it across
//! the bodies it asks Rust for. Launched with the name of a case (`cases`), the window shows views
//! of the crate's nested in each other instead, and with `owning-app` the app is one that owns what
//! Rust drops. The app's `main.swift` calls `launch` on the main thread, and its UI tests find the
//! controls by their identifiers.

mod cases;
mod generic;
mod views;

#[cfg(feature = "appkit")]
use rydshift::apple::appkit::{NsTextField, NsUserInterfaceItemIdentifier};
use rydshift::apple::either::Either;
use rydshift::apple::foundation::SwiftString;
use rydshift::apple::host::{MainThread, Platform};
#[cfg(feature = "appkit")]
use rydshift::apple::hosted::HostedNsView;
#[cfg(feature = "uikit")]
use rydshift::apple::hosted::HostedUiView;
use rydshift::apple::keyed::Keyed;
use rydshift::apple::swiftui::{
    App, Button, HStack, HorizontalAlignment, Scene, SomeView, State, Text, TextField, Toggle,
    VStack, VerticalAlignment, View, WindowGroup,
};
use rydshift::apple::task::{sleep, spawn_local};
use rydshift::apple::tasked::Tasked;
#[cfg(feature = "uikit")]
use rydshift::apple::uikit::UiLabel;

use cases::{Cases, launched_case, launched_with};

#[cfg(not(any(feature = "appkit", feature = "uikit")))]
compile_error!("the app hosts a view of AppKit's or UIKit's: `features` in its rydshift.toml");

/// A label of AppKit's in SwiftUI's content, showing `count`: SwiftUI hands it to the update each
/// time the count changes.
#[cfg(feature = "appkit")]
fn hosted(main: MainThread, platform: Platform, count: i32) -> HostedNsView {
    let shown = format!("Hosted: {count}");
    HostedNsView::new(
        main,
        Box::new(move || {
            let label = NsTextField::with_label_with_string(main, "");
            label
                .as_ns_view()
                .set_identifier(Some(&NsUserInterfaceItemIdentifier::new(
                    platform, "hosted",
                )));
            label.as_ns_view()
        }),
        Box::new(move |view| {
            if let Some(label) = NsTextField::downcast(&view.as_ns_object()) {
                label.as_ns_control().set_string_value(&shown);
            }
        }),
    )
}

/// A label of UIKit's in SwiftUI's content, showing `count`: SwiftUI hands it to the update each
/// time the count changes.
#[cfg(feature = "uikit")]
fn hosted(main: MainThread, platform: Platform, count: i32) -> HostedUiView {
    let _ = platform;
    let shown = format!("Hosted: {count}");
    HostedUiView::new(
        main,
        Box::new(move || {
            let label = UiLabel::new(main);
            label
                .as_ui_view()
                .set_accessibility_identifier(Some("hosted"));
            label.as_ui_view()
        }),
        Box::new(move |view| {
            if let Some(label) = UiLabel::downcast(&view.as_ns_object()) {
                label.set_text(Some(&shown));
            }
        }),
    )
}

/// Text, found by `identifier`.
fn label(platform: Platform, text: &str, identifier: &str) -> SomeView {
    Text::with_verbatim(platform, text).accessibility_identifier(platform, identifier)
}

/// A button labelled `title` that runs `action`, found by `identifier`.
fn button(
    main: MainThread,
    platform: Platform,
    title: &str,
    identifier: &str,
    action: Box<dyn FnMut()>,
) -> SomeView {
    let label = Text::with_verbatim(platform, title);
    Button::with_action_label(main, action, label).accessibility_identifier(platform, identifier)
}

/// A row of the list, told apart by its id, whose toggle SwiftUI keeps the state of.
#[derive(Clone)]
struct Row {
    platform: Platform,
    id: i64,
    on: State<bool>,
}

impl View for Row {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let platform = self.platform;
        let named = format!("Row {}", self.id);
        let toggled = format!("toggle-{}", self.id);
        let toggle = Toggle::with_is_on_label(
            platform,
            &self.on.projected_value(),
            Text::with_verbatim(platform, &named),
        )
        .accessibility_identifier(platform, &toggled);
        let shown = format!("state-{}", self.id);
        let state = label(
            platform,
            if self.on.wrapped_value() { "On" } else { "Off" },
            &shown,
        );
        HStack::with_alignment_spacing_content(
            platform,
            &VerticalAlignment::center(platform),
            Some(8.0),
            (toggle, state),
        )
    }
}

/// Rows of the ids from `first` to before `last`, and the buttons that put one before the first
/// and take the first away.
#[derive(Clone)]
struct Rows {
    platform: Platform,
    first: State<i64>,
    last: State<i64>,
}

impl View for Rows {
    fn body(&self, main: MainThread) -> impl View {
        let platform = self.platform;
        let first = self.first.clone();
        let insert = button(
            main,
            platform,
            "Insert",
            "insert",
            Box::new(move || first.set_wrapped_value(first.wrapped_value() - 1)),
        );
        let (first, last) = (self.first.clone(), self.last.clone());
        let remove = button(
            main,
            platform,
            "Remove",
            "remove",
            Box::new(move || {
                if first.wrapped_value() < last.wrapped_value() {
                    first.set_wrapped_value(first.wrapped_value() + 1);
                }
            }),
        );
        let ids: Vec<i64> = (self.first.wrapped_value()..self.last.wrapped_value()).collect();
        let rows = ids
            .iter()
            .map(|id| Row {
                platform,
                id: *id,
                on: State::with_initial_value(platform, false),
            })
            .collect();
        // Each id is the range's own, so no two rows share one.
        let listed = Keyed::new(platform, &ids, rows);
        VStack::with_alignment_spacing_content(
            platform,
            &HorizontalAlignment::center(platform),
            Some(8.0),
            (insert, remove, listed),
        )
    }
}

/// A count of the waits of a future the view runs while it is shown, and a button that spawns a
/// future on the main run loop, which waits, then says so.
#[derive(Clone)]
struct Waits {
    platform: Platform,
    waited: State<i32>,
    spawned: State<bool>,
}

impl View for Waits {
    fn body(&self, main: MainThread) -> impl View {
        let platform = self.platform;
        let counted = format!("Waited: {}", self.waited.wrapped_value());
        let waited = self.waited.clone();
        let shown = Tasked::new(
            main,
            label(platform, &counted, "waited"),
            Box::new(move || {
                let waited = waited.clone();
                async move {
                    if sleep(main, 0.2).await.is_ok() {
                        waited.set_wrapped_value(waited.wrapped_value() + 1);
                    }
                }
            }),
        );
        let spawned = self.spawned.clone();
        let spawn = button(
            main,
            platform,
            "Spawn",
            "spawn",
            Box::new(move || {
                let spawned = spawned.clone();
                spawn_local(main, async move {
                    if sleep(main, 0.1).await.is_ok() {
                        spawned.set_wrapped_value(true);
                    }
                });
            }),
        );
        let state = label(
            platform,
            if self.spawned.wrapped_value() {
                "Spawned: done"
            } else {
                "Spawned: waiting"
            },
            "spawned",
        );
        VStack::with_alignment_spacing_content(
            platform,
            &HorizontalAlignment::center(platform),
            Some(8.0),
            (shown, spawn, state),
        )
    }
}

/// The window's content: what SwiftUI keeps for it, and the platform it runs on.
#[derive(Clone)]
struct Testground {
    platform: Platform,
    count: State<i32>,
    enabled: State<bool>,
    name: State<SwiftString>,
    rows: Rows,
    waits: Waits,
}

impl View for Testground {
    fn body(&self, main: MainThread) -> impl View {
        let platform = self.platform;
        let count = self.count.clone();
        let increment = button(
            main,
            platform,
            "Increment",
            "increment",
            Box::new(move || count.set_wrapped_value(count.wrapped_value() + 1)),
        );
        let counted = format!("Count: {}", self.count.wrapped_value());
        let shown = label(platform, &counted, "count");
        let toggle = Toggle::with_is_on_label(
            platform,
            &self.enabled.projected_value(),
            Text::with_verbatim(platform, "Enabled"),
        )
        .accessibility_identifier(platform, "enabled");
        // One of two views SwiftUI tells apart, as the toggle chooses.
        let state = if self.enabled.wrapped_value() {
            Either::first(platform, Text::with_verbatim(platform, "On"))
        } else {
            Either::second(platform, Text::with_verbatim(platform, "Off"))
        }
        .accessibility_identifier(platform, "state");
        let field = TextField::with_text_prompt_label(
            platform,
            &self.name.projected_value(),
            None,
            Text::with_verbatim(platform, "Name"),
        )
        .accessibility_identifier(platform, "name");
        let greeted = format!("Hello, {}", self.name.wrapped_value().text());
        let greeting = label(platform, &greeted, "greeting");
        VStack::with_alignment_spacing_content(
            platform,
            &HorizontalAlignment::center(platform),
            Some(12.0),
            (
                shown,
                increment,
                toggle,
                state,
                field,
                greeting,
                self.rows.clone(),
                self.waits.clone(),
                hosted(main, platform, self.count.wrapped_value()),
            ),
        )
        .padding_f64(platform, 20.0)
    }
}

/// The window: the testground, or the case the app is launched with.
#[derive(Clone)]
struct Window {
    platform: Platform,
    testground: Testground,
    cases: Cases,
}

impl View for Window {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let platform = self.platform;
        if launched_case().is_some() {
            Either::first(platform, self.cases.clone())
        } else {
            Either::second(platform, self.testground.clone())
        }
    }
}

/// An app that owns a closure, which the platform makes as it launches.
struct OwningApp {
    platform: Platform,
    title: Box<dyn Fn() -> String>,
}

impl App for OwningApp {
    fn new(main: MainThread) -> Self {
        let _ = main;
        let Some(platform) = Platform::detect() else {
            panic!("the app launched on no Apple platform");
        };
        OwningApp {
            platform,
            title: Box::new(|| String::from("Owned")),
        }
    }

    fn body(&self, main: MainThread) -> impl Scene {
        let _ = main;
        WindowGroup::with_make_content_content(
            self.platform,
            label(self.platform, &(self.title)(), "owned"),
        )
    }
}

/// The app, of one window, which the platform makes as it launches.
struct TestgroundApp {
    content: Window,
}

impl App for TestgroundApp {
    fn new(main: MainThread) -> Self {
        let _ = main;
        let Some(platform) = Platform::detect() else {
            panic!("the app launched on no Apple platform");
        };
        TestgroundApp {
            content: Window {
                platform,
                testground: Testground {
                    platform,
                    count: State::with_initial_value(platform, 0),
                    enabled: State::with_initial_value(platform, false),
                    name: State::with_initial_value(platform, SwiftString::new(platform, "")),
                    rows: Rows {
                        platform,
                        first: State::with_initial_value(platform, 0),
                        last: State::with_initial_value(platform, 3),
                    },
                    waits: Waits {
                        platform,
                        waited: State::with_initial_value(platform, 0),
                        spawned: State::with_initial_value(platform, false),
                    },
                },
                cases: Cases {
                    platform,
                    shown: State::with_initial_value(platform, true),
                    refreshed: State::with_initial_value(platform, 0),
                },
            },
        }
    }

    fn body(&self, main: MainThread) -> impl Scene {
        let _ = main;
        WindowGroup::with_make_content_content(self.content.platform, self.content.clone())
    }
}

/// Runs the app until it ends.
pub fn launch(main: MainThread) {
    if launched_with("owning-app") {
        OwningApp::main(main);
    } else {
        TestgroundApp::main(main);
    }
}
