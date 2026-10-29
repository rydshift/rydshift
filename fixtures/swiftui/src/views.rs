//! Views of the crate's, each conforming to SwiftUI's `View` itself: a body built of the
//! platform's views and a modifier is an opaque type, `some View`, generic code over views is
//! bounded by the protocol, and a generic view conforms where what it holds does.

use rydshift::apple::host::{MainThread, Platform};

use crate::ui::{Text, View, padded};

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
}
