//! Views of the crate's, each conforming to SwiftUI's `View` itself: a body built of the
//! platform's views and modifiers is an opaque type, `some View`, generic code over views is
//! bounded by the protocol, a generic view conforms where what it holds does, a view runs a Rust
//! future while it is shown, and an app is made by the platform of its scenes.

use std::cell::Cell;

use rydshift::apple::either::Either;
use rydshift::apple::foundation::SwiftString;
use rydshift::apple::host::{MainThread, Platform};
use rydshift::apple::keyed::Keyed;
use rydshift::apple::swiftui::{
    App, Button, HorizontalAlignment, Scene, State, Text, TextField, Toggle, VStack, View,
    WindowGroup,
};
use rydshift::apple::task::sleep;
use rydshift::apple::tasked::Tasked;

/// `view` with room around it, of any view.
fn framed<V: View>(platform: Platform, view: V) -> impl View {
    view.padding_f64(platform, 8.0)
}

/// Views one above another, at the stack's own spacing.
fn stacked<Content: View>(platform: Platform, content: Content) -> VStack<Content> {
    VStack::with_alignment_spacing_content(
        platform,
        &HorizontalAlignment::center(platform),
        None,
        content,
    )
}

/// A greeting of `name`.
pub struct Greeting {
    platform: Platform,
    name: &'static str,
}

impl View for Greeting {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        framed(self.platform, Text::with_verbatim(self.platform, self.name))
    }
}

/// A view around another, which is a view where what it holds is.
pub struct Boxed<V> {
    platform: Platform,
    inner: V,
}

impl<V: View + Copy> View for Boxed<V> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        framed(self.platform, self.inner)
    }
}

/// A direct conformance selected for one specialization uses a nominal conformer.
pub struct Specialized<T> {
    platform: Platform,
    value: T,
}

impl View for Specialized<u32> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        Text::with_verbatim(self.platform, &format!("Specialized: {}", self.value))
    }
}

trait Shown {}

impl Shown for u32 {}

/// A Rust-only bound is carried by the nominal conformer's witness.
pub struct RustBound<T> {
    platform: Platform,
    value: T,
}

impl<T: Shown + Copy> View for RustBound<T> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (main, self.value);
        Text::with_verbatim(self.platform, "Rust bound")
    }
}

/// A title above its framed text, in a stack built of a pair, found by its identifier.
pub struct Card {
    platform: Platform,
    title: &'static str,
}

impl View for Card {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let title = Text::with_verbatim(self.platform, self.title);
        let text = framed(self.platform, Text::with_verbatim(self.platform, "text"));
        stacked(self.platform, (title, text)).accessibility_identifier(self.platform, "card")
    }
}

/// Two views one after another, given as a pair, which the builder makes one view of.
#[derive(Clone, Copy)]
pub struct Pair {
    platform: Platform,
}

impl View for Pair {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        (
            Text::with_verbatim(self.platform, "first"),
            Text::with_verbatim(self.platform, "second"),
        )
    }
}

/// A count SwiftUI keeps, shown above a button that adds one to it.
pub struct Counter {
    platform: Platform,
    count: State<i32>,
}

impl View for Counter {
    fn body(&self, main: MainThread) -> impl View {
        let shown = Text::with_verbatim(
            self.platform,
            &format!("Count: {}", self.count.wrapped_value()),
        );
        let count = self.count.clone();
        let label = Text::with_verbatim(self.platform, "Add");
        let add = Button::with_action_label(
            main,
            Box::new(move || count.set_wrapped_value(count.wrapped_value() + 1)),
            label,
        );
        stacked(self.platform, (shown, add))
    }
}

/// A view whose Rust value changes through a shared reference. Its Swift conformance holds the
/// value in one reference box, so every platform copy observes the same count.
pub struct SharedCount {
    platform: Platform,
    count: Cell<u32>,
}

impl View for SharedCount {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        Text::with_verbatim(self.platform, &format!("Shared: {}", self.count.get()))
    }
}

/// A view whose final platform release runs its Rust destructor once.
pub struct Dropping {
    platform: Platform,
}

impl Drop for Dropping {
    fn drop(&mut self) {
        println!("dropped the view");
    }
}

impl View for Dropping {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        Text::with_verbatim(self.platform, "dropping")
    }
}

/// A view of text it owns, which conforms itself: nothing of it is dropped but storage.
pub struct Named {
    platform: Platform,
    name: String,
}

impl View for Named {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        Text::with_verbatim(self.platform, &self.name)
    }
}

/// A view that holds a closure, which its box drops with it.
pub struct Counted {
    platform: Platform,
    count: Box<dyn Fn() -> usize>,
}

impl View for Counted {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        Text::with_verbatim(self.platform, &format!("Counted: {}", (self.count)()))
    }
}

/// A view of any value, whose box is handed the drop of the one it holds.
pub struct Holding<T> {
    platform: Platform,
    held: Option<T>,
}

impl<T> View for Holding<T> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        Text::with_verbatim(
            self.platform,
            if self.held.is_some() { "held" } else { "none" },
        )
    }
}

/// Every way a view of the crate's is content: in a tuple, an optional and a tuple within one, as
/// the whole of it, and through generic code.
pub struct Nested {
    platform: Platform,
}

impl View for Nested {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let shown = framed(
            self.platform,
            Dropping {
                platform: self.platform,
            },
        );
        let content = (
            Named {
                platform: self.platform,
                name: String::from("named"),
            },
            Counted {
                platform: self.platform,
                count: Box::new(|| 3),
            },
            Specialized {
                platform: self.platform,
                value: 5_u32,
            },
            (
                Holding {
                    platform: self.platform,
                    held: Some(Dropping {
                        platform: self.platform,
                    }),
                },
                Some(Dropping {
                    platform: self.platform,
                }),
            ),
            SharedCount {
                platform: self.platform,
                count: Cell::new(1),
            },
            shown,
        );
        stacked(self.platform, content)
    }
}

/// A view whose body is another of the crate's, which a box conforms for.
pub struct Given {
    platform: Platform,
}

impl View for Given {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        Dropping {
            platform: self.platform,
        }
    }
}

/// A switch and a field SwiftUI keeps the state of, each shown beside it.
pub struct Settings {
    platform: Platform,
    on: State<bool>,
    name: State<SwiftString>,
}

impl View for Settings {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let platform = self.platform;
        let switch = Toggle::with_is_on_label(
            platform,
            &self.on.projected_value(),
            Text::with_verbatim(platform, "Enabled"),
        );
        let state =
            Text::with_verbatim(platform, if self.on.wrapped_value() { "On" } else { "Off" });
        let field = TextField::with_text_prompt_label(
            platform,
            &self.name.projected_value(),
            None,
            Text::with_verbatim(platform, "Name"),
        );
        let greeting = format!("Hello, {}", self.name.wrapped_value().text());
        stacked(
            platform,
            (
                switch,
                state,
                field,
                Text::with_verbatim(platform, &greeting),
            ),
        )
    }
}

/// Rows SwiftUI tells apart by their ids, where no two share one.
pub struct Listed {
    platform: Platform,
    ids: &'static [i64],
}

impl View for Listed {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let rows = self
            .ids
            .iter()
            .map(|id| Text::with_verbatim(self.platform, &format!("row {id}")))
            .collect();
        Keyed::new(self.platform, self.ids, rows)
    }
}

/// A text alone, or a stack of two, as Rust chooses: one of two views SwiftUI tells apart.
pub struct Chosen {
    platform: Platform,
    stacked: bool,
}

impl View for Chosen {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let platform = self.platform;
        if self.stacked {
            Either::second(
                platform,
                stacked(
                    platform,
                    (
                        Text::with_verbatim(platform, "top"),
                        Text::with_verbatim(platform, "bottom"),
                    ),
                ),
            )
        } else {
            Either::first(platform, Text::with_verbatim(platform, "alone"))
        }
    }
}

/// A count SwiftUI keeps, which a future adds one to once it has waited, each time the view
/// appears.
pub struct Waiting {
    platform: Platform,
    waited: State<i32>,
}

impl View for Waiting {
    fn body(&self, main: MainThread) -> impl View {
        let text = Text::with_verbatim(
            self.platform,
            &format!("Waited: {}", self.waited.wrapped_value()),
        );
        let waited = self.waited.clone();
        Tasked::new(
            main,
            text,
            Box::new(move || {
                let waited = waited.clone();
                async move {
                    if sleep(main, 0.01).await.is_ok() {
                        waited.set_wrapped_value(waited.wrapped_value() + 1);
                    }
                }
            }),
        )
    }
}

/// An app of one window, which the platform makes as it launches.
pub struct Launched {
    platform: Platform,
}

impl App for Launched {
    fn new(main: MainThread) -> Self {
        let _ = main;
        let Some(platform) = Platform::detect() else {
            panic!("an app launched on no Apple platform");
        };
        Launched { platform }
    }

    fn body(&self, main: MainThread) -> impl Scene {
        let _ = main;
        WindowGroup::with_make_content_content(
            self.platform,
            Greeting {
                platform: self.platform,
                name: "app",
            },
        )
    }
}

/// An app made by its initializer, whichever app it is.
fn launched_by<A: App>(main: MainThread) -> A {
    A::new(main)
}

fn launching<A: App>() -> fn(MainThread) -> A {
    A::new
}

pub fn main() {
    let (Some(platform), Some(main)) = (Platform::detect(), MainThread::detect()) else {
        return;
    };
    let greeting = Greeting {
        platform,
        name: "Ada",
    };
    let _view = greeting.body(main);
    println!("made the view of {}", greeting.name);
    let boxed = Boxed {
        platform,
        inner: Pair { platform },
    };
    let _boxed = boxed.body(main);
    println!("made the boxed view");
    let specialized = Specialized {
        platform,
        value: 7_u32,
    };
    let _specialized = specialized.padding_f64(platform, 1.0);
    println!("made the specialized conformer");
    let rust_bound = RustBound {
        platform,
        value: 9_u32,
    };
    let _rust_bound = rust_bound.padding_f64(platform, 1.0);
    println!("made the Rust-bound conformer");
    let card = Card {
        platform,
        title: "Title",
    };
    let _card = card.body(main);
    println!("made the card of {}", card.title);
    let pair = Pair { platform };
    let _pair = pair.body(main);
    println!("made the pair");
    let counter = Counter {
        platform,
        count: State::with_initial_value(platform, 0),
    };
    let _counter = counter.body(main);
    println!("made the counter");
    let shared_count = SharedCount {
        platform,
        count: Cell::new(1),
    };
    shared_count.count.set(2);
    let shared_view = shared_count.padding_f64(platform, 1.0);
    let keeps_opaque = |made| {
        let _ = made;
        true
    };
    println!("boxed the shared view: {}", keeps_opaque(shared_view));
    let branched_count = SharedCount {
        platform,
        count: Cell::new(2),
    };
    let use_small_padding = branched_count.count.get() == 2;
    let branched_view = if use_small_padding {
        branched_count.padding_f64(platform, 2.0)
    } else {
        branched_count.padding_f64(platform, 3.0)
    };
    let _ = branched_view;
    println!("made the branched shared view");
    let dropping = Dropping { platform };
    let _dropping = dropping.padding_f64(platform, 1.0);
    println!("boxed the dropping view");
    let nested = Nested { platform };
    let _nested = nested.body(main);
    println!("made the nested views");
    let given = Given { platform };
    let _given = given.body(main).padding_f64(platform, 1.0);
    println!("made the given view");
    let pair = (
        Named {
            platform,
            name: String::from("paired"),
        },
        Dropping { platform },
    )
        .padding_f64(platform, 1.0);
    println!("made the pair of views");
    let _ = pair;
    let settings = Settings {
        platform,
        on: State::with_initial_value(platform, false),
        name: State::with_initial_value(platform, SwiftString::new(platform, "Ada")),
    };
    let _settings = settings.body(main);
    println!(
        "made the settings of {}",
        settings.name.wrapped_value().text()
    );
    let listed = Listed {
        platform,
        ids: &[3, 1, 2],
    };
    let _listed = listed.body(main);
    let rows = vec![
        Text::with_verbatim(platform, "a"),
        Text::with_verbatim(platform, "b"),
    ];
    let shared = Keyed::new(platform, &[1, 1], rows);
    println!("rows sharing an id are listed: {}", shared.is_some());
    for stacked in [false, true] {
        let chosen = Chosen { platform, stacked };
        let _chosen = chosen.body(main);
    }
    println!("made both views of the choice");
    let waiting = Waiting {
        platform,
        waited: State::with_initial_value(platform, 0),
    };
    let _waiting = waiting.body(main);
    println!("made the waiting view");
    let launched = Launched::new(main);
    let _scene = launched.body(main);
    println!("made the app's scene");
    let bounded = launched_by::<Launched>(main);
    let _scene = bounded.body(main);
    let made = launching::<Launched>()(main);
    let _scene = made.body(main);
    println!("made the app through its bound");
}
