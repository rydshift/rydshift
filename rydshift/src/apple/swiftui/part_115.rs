// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UnitPoint {
    /// `SwiftUICore.UnitPoint.x`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "x"))]
    pub fn x(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.UnitPoint.x`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "x", set))]
    pub fn set_x(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.UnitPoint.y`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "y"))]
    pub fn y(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.UnitPoint.y`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "y", set))]
    pub fn set_y(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.UnitPoint.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUICore.UnitPoint.init(x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(x:y:)"))]
    pub fn with_x_y(platform: Platform, x: f64, y: f64) -> UnitPoint {
        let _ = (x, y);
        platform.never()
    }

    /// `SwiftUICore.UnitPoint.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUICore.UnitPoint.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "center"))]
    pub fn center(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUICore.UnitPoint.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leading"))]
    pub fn leading(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUICore.UnitPoint.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trailing"))]
    pub fn trailing(platform: Platform) -> UnitPoint {
        platform.never()
    }
}

impl UnitPoint {
    /// `SwiftUICore.UnitPoint.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "top"))]
    pub fn top(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUICore.UnitPoint.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottom"))]
    pub fn bottom(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUICore.UnitPoint.topLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "topLeading"))]
    pub fn top_leading(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUICore.UnitPoint.topTrailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "topTrailing"))]
    pub fn top_trailing(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUICore.UnitPoint.bottomLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottomLeading"))]
    pub fn bottom_leading(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUICore.UnitPoint.bottomTrailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottomTrailing"))]
    pub fn bottom_trailing(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUICore.UnitPoint.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.UserInterfaceSizeClass`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUICore.UserInterfaceSizeClass")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UserInterfaceSizeClass {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "compact"))]
    Compact,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
}

/// `SwiftUICore.VStackLayout`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.VStackLayout"))]
pub struct VStackLayout {
    pub(crate) absent: Absent,
}

impl Clone for VStackLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl VStackLayout {
    /// `SwiftUICore.VStackLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> HorizontalAlignment {
        match self.absent {}
    }

    /// Sets `SwiftUICore.VStackLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&mut self, value: &HorizontalAlignment) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUICore.VerticalAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.VerticalAlignment")
)]
pub struct VerticalAlignment {
    pub(crate) absent: Absent,
}

impl Clone for VerticalAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl VerticalAlignment {
    /// `SwiftUICore.VerticalAlignment.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "top"))]
    pub fn top(platform: Platform) -> VerticalAlignment {
        platform.never()
    }

    /// `SwiftUICore.VerticalAlignment.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "center"))]
    pub fn center(platform: Platform) -> VerticalAlignment {
        platform.never()
    }

    /// `SwiftUICore.VerticalAlignment.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottom"))]
    pub fn bottom(platform: Platform) -> VerticalAlignment {
        platform.never()
    }

    /// `SwiftUICore.VerticalAlignment.firstTextBaseline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "firstTextBaseline"))]
    pub fn first_text_baseline(platform: Platform) -> VerticalAlignment {
        platform.never()
    }

    /// `SwiftUICore.VerticalAlignment.lastTextBaseline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lastTextBaseline"))]
    pub fn last_text_baseline(platform: Platform) -> VerticalAlignment {
        platform.never()
    }
}

/// `SwiftUICore.VerticalDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUICore.VerticalDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VerticalDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "up"))]
    Up,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "down"))]
    Down,
}
