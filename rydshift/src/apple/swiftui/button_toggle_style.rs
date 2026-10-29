// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.ButtonToggleStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ButtonToggleStyle")
)]
pub struct ButtonToggleStyle {
    pub(crate) absent: Absent,
}

impl Clone for ButtonToggleStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ButtonToggleStyle {
    /// `SwiftUI.ButtonToggleStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ButtonToggleStyle {
        platform.never()
    }
}

/// `SwiftUICore.Capsule`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Capsule"))]
pub struct Capsule {
    pub(crate) absent: Absent,
}

impl Clone for Capsule {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Capsule {
    /// `SwiftUICore.Capsule.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> RoundedCornerStyle {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Capsule.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&mut self, value: RoundedCornerStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Capsule.init(style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:)"))]
    pub fn with_style(platform: Platform, style: RoundedCornerStyle) -> Capsule {
        let _ = style;
        platform.never()
    }

    /// `SwiftUICore.Capsule.path(in:)`.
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
}

/// `SwiftUICore.Circle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Circle"))]
pub struct Circle {
    pub(crate) absent: Absent,
}

impl Clone for Circle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Circle {
    /// `SwiftUICore.Circle.path(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(in:)"))]
    pub fn path(&self, rect: CgRect) -> Path {
        let _ = rect;
        match self.absent {}
    }

    /// `SwiftUICore.Circle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Circle {
        platform.never()
    }

    /// `SwiftUICore.Circle.sizeThatFits(_:)`.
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
}

/// `SwiftUICore.Color`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Color"))]
pub struct Color {
    pub(crate) absent: Absent,
}

impl Clone for Color {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
