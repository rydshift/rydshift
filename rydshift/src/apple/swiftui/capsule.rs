// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.Capsule`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Capsule"))]
pub struct Capsule {
    pub(crate) absent: Absent,
}

impl Clone for Capsule {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Capsule` to `SwiftUI.View`.
impl View for Capsule {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl Capsule {
    /// `SwiftUI.Capsule.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> RoundedCornerStyle {
        match self.absent {}
    }

    /// Sets `SwiftUI.Capsule.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&mut self, value: RoundedCornerStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Capsule.init(style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:)"))]
    pub fn with_style(platform: Platform, style: RoundedCornerStyle) -> Capsule {
        let _ = style;
        platform.never()
    }

    /// `SwiftUI.Capsule.path(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(in:)"))]
    pub fn path(&self, r: CgRect) -> Path {
        let _ = r;
        match self.absent {}
    }
}

/// `SwiftUI.CheckboxToggleStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.CheckboxToggleStyle", available = "macOS 15.0")
)]
pub struct CheckboxToggleStyle {
    pub(crate) absent: Absent,
}

impl Clone for CheckboxToggleStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CheckboxToggleStyle {
    /// `SwiftUI.CheckboxToggleStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> CheckboxToggleStyle {
        platform.never()
    }

    /// `SwiftUI.CheckboxToggleStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "makeBody(configuration:)",
            main_actor,
            available = "macOS 15.0"
        )
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &ToggleStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.Circle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Circle"))]
pub struct Circle {
    pub(crate) absent: Absent,
}

impl Clone for Circle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Circle` to `SwiftUI.View`.
impl View for Circle {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl Circle {
    /// `SwiftUI.Circle.path(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(in:)"))]
    pub fn path(&self, rect: CgRect) -> Path {
        let _ = rect;
        match self.absent {}
    }

    /// `SwiftUI.Circle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Circle {
        platform.never()
    }

    /// `SwiftUI.Circle.sizeThatFits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeThatFits(_:)"))]
    pub fn size_that_fits(&self, proposal: &ProposedViewSize) -> CgSize {
        let _ = proposal;
        match self.absent {}
    }
}

/// `SwiftUI.CircularProgressViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.CircularProgressViewStyle")
)]
pub struct CircularProgressViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for CircularProgressViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CircularProgressViewStyle {
    /// `SwiftUI.CircularProgressViewStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CircularProgressViewStyle {
        platform.never()
    }

    /// `SwiftUI.CircularProgressViewStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &ProgressViewStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.Color`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Color"))]
pub struct Color {
    pub(crate) absent: Absent,
}

impl Clone for Color {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Color` to `SwiftUI.View`.
impl View for Color {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}
