//! Views of the crate's nested in each other, one case shown at a time: the one the environment the
//! app is launched in names, so a case SwiftUI cannot draw ends its own test alone.

use std::cell::Cell;
use std::env;

use rydshift::apple::either::Either;
use rydshift::apple::host::{MainThread, Platform};
use rydshift::apple::swiftui::{SomeView, State, View};

use crate::generic::{
    Keeping, asked, chosen, column, either, first_of, framed, keyed, lent, made, same,
};
use crate::views::{
    Celled, Cloning, Computed, Copying, Counted, DescribedPair, Dropping, Given, Holding, Listed,
    Marked, Named, Paired, Pressed, Shown, Specialized, Stacked, alive, text,
};
use crate::{button, label};

/// The case the app is launched with, by its environment: macOS opens an argument as a document.
pub fn launched_case() -> Option<String> {
    env::var("TESTGROUND_CASE").ok()
}

/// Whether the app is launched with the case `name`.
pub fn launched_with(name: &str) -> bool {
    launched_case().is_some_and(|case| case == name)
}

fn named(platform: Platform, name: &str, identifier: &'static str) -> Named {
    Named {
        platform,
        name: String::from(name),
        identifier,
    }
}

/// A view of text, elements, a closure and a cell it owns, in a stack.
pub struct Owning {
    pub platform: Platform,
}

impl View for Owning {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let platform = self.platform;
        column(
            platform,
            (
                named(platform, "Ada", "named"),
                Listed {
                    platform,
                    items: vec![1, 2],
                    identifier: "listed",
                },
                Computed {
                    platform,
                    compute: Box::new(|| 3),
                    identifier: "computed",
                },
                Celled {
                    platform,
                    count: Cell::new(4),
                    identifier: "celled",
                },
            ),
        )
    }
}

/// Views SwiftUI shows until a button hides them, by which each has been dropped.
#[derive(Clone)]
pub struct Released {
    pub platform: Platform,
    pub shown: State<bool>,
    pub refreshed: State<i32>,
}

impl View for Released {
    fn body(&self, main: MainThread) -> impl View {
        let platform = self.platform;
        let shown = self.shown.clone();
        let hide = button(
            main,
            platform,
            "Hide",
            "hide",
            Box::new(move || shown.set_wrapped_value(false)),
        );
        let refreshed = self.refreshed.clone();
        let refresh = button(
            main,
            platform,
            "Refresh",
            "refresh",
            Box::new(move || refreshed.set_wrapped_value(refreshed.wrapped_value() + 1)),
        );
        let counted = format!(
            "{} at {}",
            if alive() > 0 { "Alive" } else { "Dropped" },
            self.refreshed.wrapped_value()
        );
        let dropping = self.shown.wrapped_value().then(|| {
            (
                Dropping::new(platform, "dropping"),
                Holding {
                    platform,
                    held: Some(Dropping::new(platform, "unseen")),
                    identifier: "holding",
                },
            )
        });
        column(
            platform,
            (hide, refresh, label(platform, &counted, "alive"), dropping),
        )
    }
}

/// A view at two of its arguments, each with an impl of its own.
pub struct Specializing {
    pub platform: Platform,
}

impl View for Specializing {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let platform = self.platform;
        column(
            platform,
            (
                Specialized {
                    platform,
                    value: 5_u32,
                    identifier: "number",
                },
                Specialized {
                    platform,
                    value: String::from("five"),
                    identifier: "words",
                },
            ),
        )
    }
}

/// Views whose impls traits of Rust's bound.
pub struct Bounded {
    pub platform: Platform,
}

impl View for Bounded {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let platform = self.platform;
        column(
            platform,
            (
                Shown {
                    platform,
                    value: 6_u32,
                    identifier: "shown-number",
                },
                Shown {
                    platform,
                    value: String::from("six"),
                    identifier: "shown-words",
                },
                DescribedPair {
                    platform,
                    first: true,
                    second: 'c',
                    identifier: "described",
                },
                Counted {
                    platform,
                    numbers: [1, 2, 3],
                    identifier: "counted",
                },
            ),
        )
    }
}

/// Views in boxes of their own that SwiftUI keeps the state of, and a struct of the crate's that
/// holds a stack of one.
pub struct Stateful {
    pub platform: Platform,
}

impl View for Stateful {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let platform = self.platform;
        let pressed = |value: &str, press, identifier| Pressed {
            platform,
            value: String::from(value),
            count: State::with_initial_value(platform, 0),
            press,
            identifier,
        };
        column(
            platform,
            (
                pressed("First", "press-first", "pressed-first"),
                pressed("Second", "press-second", "pressed-second"),
                Stacked {
                    platform,
                    stack: column(platform, Dropping::new(platform, "stacked")),
                },
            ),
        )
    }
}

/// Views around other views, each copied or cloned for its body.
pub struct Around {
    pub platform: Platform,
}

impl View for Around {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let platform = self.platform;
        let marked = |identifier| Marked {
            platform,
            text: "Copied",
            identifier,
        };
        column(
            platform,
            (
                Copying {
                    platform,
                    inner: marked("copied"),
                },
                Cloning {
                    platform,
                    inner: marked("cloned"),
                },
                Cloning {
                    platform,
                    inner: named(platform, "Around", "around-named"),
                },
                Cloning {
                    platform,
                    inner: Dropping::new(platform, "around-dropping"),
                },
                Cloning {
                    platform,
                    inner: (
                        named(platform, "Pair", "around-first"),
                        Dropping::new(platform, "around-second"),
                    ),
                },
                Cloning {
                    platform,
                    inner: Cloning {
                        platform,
                        inner: Some(Dropping::new(platform, "around-twice")),
                    },
                },
            ),
        )
    }
}

/// Views whose bodies are views of the crate's, and tuples of them, as they are.
pub struct Bodies {
    pub platform: Platform,
}

impl View for Bodies {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let platform = self.platform;
        column(
            platform,
            (
                Given {
                    platform,
                    identifier: "given",
                },
                Paired {
                    platform,
                    first: "paired-first",
                    second: "paired-second",
                },
            ),
        )
    }
}

/// Optionals of views, and tuples of them.
pub struct Optionals {
    pub platform: Platform,
}

impl View for Optionals {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let platform = self.platform;
        let present = Some(Dropping::new(platform, "present"));
        let absent: Option<Dropping> = None;
        let pair = Some((
            named(platform, "Some", "some-first"),
            Dropping::new(platform, "some-second"),
        ));
        let nested = (present, (absent, pair), ());
        column(platform, nested)
    }
}

/// Generic code that takes a view and gives what the platform makes of it.
pub struct Taken {
    pub platform: Platform,
}

impl View for Taken {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let platform = self.platform;
        let dropping = framed(platform, Dropping::new(platform, "framed"));
        let pair = framed(
            platform,
            (
                named(platform, "Framed", "framed-first"),
                Dropping::new(platform, "framed-second"),
            ),
        );
        let shown = framed(
            platform,
            Shown {
                platform,
                value: 7_u32,
                identifier: "framed-shown",
            },
        );
        column(platform, (dropping, pair, shown))
    }
}

/// Generic code that gives back, borrows, collects, keeps, makes or drops the view it is handed.
pub struct Kept {
    pub platform: Platform,
}

impl View for Kept {
    fn body(&self, main: MainThread) -> impl View {
        let platform = self.platform;
        let lent_dropping = Dropping::new(platform, "lent");
        let lent_view = lent(platform, &lent_dropping);
        let asked_view = asked(platform, main, &Dropping::new(platform, "asked"));
        let first = first_of(vec![
            Dropping::new(platform, "first"),
            Dropping::new(platform, "unseen"),
        ]);
        let pair = same((
            named(platform, "Same", "same-first"),
            Dropping::new(platform, "same-second"),
        ));
        column(
            platform,
            (
                same(Dropping::new(platform, "same")),
                (lent_view, asked_view),
                first,
                Keeping::new(Dropping::new(platform, "kept")).taken(),
                made(|| Dropping::new(platform, "made")),
                chosen(
                    Dropping::new(platform, "chosen"),
                    Dropping::new(platform, "unseen"),
                    true,
                ),
                pair,
            ),
        )
    }
}

/// Views of the crate's in the platform's own views, and either of two.
pub struct Placed {
    pub platform: Platform,
}

impl View for Placed {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let platform = self.platform;
        let rows = keyed(
            platform,
            vec![
                Dropping::new(platform, "row-0"),
                Dropping::new(platform, "row-1"),
            ],
        );
        let chosen = either(
            platform,
            Dropping::new(platform, "either"),
            named(platform, "Other", "unseen"),
            true,
        );
        let direct: Either<Named, Dropping> =
            Either::second(platform, Dropping::new(platform, "either-direct"));
        column(platform, (rows, chosen, direct))
    }
}

/// What gives a view of the crate's as `impl View`, which hides it.
fn hidden(platform: Platform, identifier: &'static str) -> impl View {
    Dropping::new(platform, identifier)
}

/// What gives a tuple as `impl View`.
fn hidden_pair(platform: Platform) -> impl View {
    (
        named(platform, "Hidden", "hidden-first"),
        Dropping::new(platform, "hidden-second"),
    )
}

/// Modifiers of views of the crate's, of tuples, of optionals, and of what hides them.
pub struct Modified {
    pub platform: Platform,
}

impl View for Modified {
    fn body(&self, main: MainThread) -> impl View {
        let platform = self.platform;
        let pair: SomeView = (
            named(platform, "Pair", "modified-first"),
            Dropping::new(platform, "modified-second"),
        )
            .padding_f64(platform, 1.0);
        let some = Some(Dropping::new(platform, "modified-some")).padding_f64(platform, 1.0);
        let given = Given {
            platform,
            identifier: "modified-given",
        };
        let body = given.body(main).padding_f64(platform, 1.0);
        let opaque = hidden(platform, "hidden").padding_f64(platform, 1.0);
        let opaque_pair = hidden_pair(platform).padding_f64(platform, 1.0);
        let plain = text(platform, "Plain").accessibility_identifier(platform, "plain");
        column(
            platform,
            (
                pair,
                some,
                body,
                opaque,
                opaque_pair,
                hidden(platform, "hidden-direct"),
                plain,
            ),
        )
    }
}

/// The case the app is launched with, where it is launched with one.
#[derive(Clone)]
pub struct Cases {
    pub platform: Platform,
    pub shown: State<bool>,
    pub refreshed: State<i32>,
}

impl View for Cases {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let platform = self.platform;
        let held = (
            launched_with("owning").then_some(Owning { platform }),
            launched_with("released").then(|| Released {
                platform,
                shown: self.shown.clone(),
                refreshed: self.refreshed.clone(),
            }),
            launched_with("specializing").then_some(Specializing { platform }),
            launched_with("bounded").then_some(Bounded { platform }),
            launched_with("around").then_some(Around { platform }),
            launched_with("stateful").then_some(Stateful { platform }),
        );
        let handed = (
            launched_with("bodies").then_some(Bodies { platform }),
            launched_with("optionals").then_some(Optionals { platform }),
            launched_with("taken").then_some(Taken { platform }),
            launched_with("kept").then_some(Kept { platform }),
            launched_with("placed").then_some(Placed { platform }),
            launched_with("modified").then_some(Modified { platform }),
        );
        column(platform, (held, handed))
    }
}
