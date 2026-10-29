//! Views of the crate's, each conforming to SwiftUI's `View` itself: a body built of the
//! platform's views and a modifier is an opaque type, `some View`, generic code over views is
//! bounded by the protocol, and a generic view conforms where what it holds does.

use rydshift::apple::host::{MainThread, Platform};

use crate::ui::{Button, State, Text, VStack, View, padded};

/// `view` with room around it, of any view.
fn framed<V: View>(platform: Platform, view: V) -> impl View {
    padded(view, platform, 8.0)
}

/// A greeting of `name`.
pub struct Greeting {
    platform: Platform,
    name: &'static str,
}

impl View for Greeting {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        framed(self.platform, Text::verbatim(self.platform, self.name))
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

/// A title above its framed text, in a stack built of a pair.
pub struct Card {
    platform: Platform,
    title: &'static str,
}

impl View for Card {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let title = Text::verbatim(self.platform, self.title);
        let text = framed(self.platform, Text::verbatim(self.platform, "text"));
        VStack::new(self.platform, (title, text))
    }
}

/// Two views one after another, given as a pair, which the builder makes one view of.
pub struct Pair {
    platform: Platform,
}

impl View for Pair {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        (
            Text::verbatim(self.platform, "first"),
            Text::verbatim(self.platform, "second"),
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
        let shown = Text::verbatim(self.platform, &format!("Count: {}", self.count.get(main)));
        let count = self.count.clone();
        let label = Text::verbatim(self.platform, "Add");
        let add = Button::new(
            main,
            Box::new(move || count.set(main, count.get(main) + 1)),
            label,
        );
        VStack::new(self.platform, (shown, add))
    }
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
        inner: Text::verbatim(platform, "inside"),
    };
    let _boxed = boxed.body(main);
    println!("made the boxed view");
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
        count: State::new(platform, 0),
    };
    let _counter = counter.body(main);
    println!("made the counter");
}
