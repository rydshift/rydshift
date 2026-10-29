//! What the fixtures bind of SwiftUI: a protocol a type conforms to itself, a view of the
//! platform's, and a modifier, which gives a view only SwiftUI knows the type of.

use rydshift::apple::host::{Absent, MainThread, Platform};

/// `SwiftUI.View`, which a type conforms to itself.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.View"))]
pub trait View: Sized {
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "body", property))]
    fn body(&self, main: MainThread) -> impl View;
}

/// `SwiftUI.Text`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Text"))]
#[derive(Clone, Copy)]
pub struct Text {
    absent: Absent,
}

impl Text {
    /// `SwiftUI.Text.init(verbatim:)`: `content`, never looked up as a localization's key.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(verbatim:)"))]
    pub fn verbatim(platform: Platform, content: &str) -> Text {
        let _ = content;
        platform.never()
    }
}

/// The platform's own conformance, which native code needs to type-check.
impl View for Text {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<Text>()
    }
}

/// `some SwiftUI.View`: a view only SwiftUI knows the type of, which a modifier gives. Natively it
/// is what the modifier gives, and every opaque type of the platform's reveals it.
#[cfg_attr(rydshift, rydshift_tool::apple(opaque = "SwiftUI.View"))]
pub struct SomeView {
    absent: Absent,
}

/// The platform's own conformance, which native code needs to type-check.
impl View for SomeView {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.View.padding(_:)`: `view` with `length` of room around it.
#[cfg_attr(rydshift, rydshift_tool::apple(method = "padding(_:)"))]
pub fn padded<V: View>(view: V, platform: Platform, length: f64) -> impl View {
    let _ = (view, length);
    platform.never::<SomeView>()
}
