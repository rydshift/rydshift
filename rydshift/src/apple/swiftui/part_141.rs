// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl VerticalDirectionSet {
    /// `SwiftUI.VerticalDirection.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> i8 {
        match self.absent {}
    }

    /// `SwiftUI.VerticalDirection.Set.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: i8) -> VerticalDirectionSet {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.VerticalDirection.Set.up`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "up"))]
    pub fn up(platform: Platform) -> VerticalDirectionSet {
        platform.never()
    }

    /// `SwiftUI.VerticalDirection.Set.down`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "down"))]
    pub fn down(platform: Platform) -> VerticalDirectionSet {
        platform.never()
    }

    /// `SwiftUI.VerticalDirection.Set.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> VerticalDirectionSet {
        platform.never()
    }

    /// `SwiftUI.VerticalDirection.Set.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, direction: VerticalDirection) -> VerticalDirectionSet {
        let _ = direction;
        platform.never()
    }
}

/// `SwiftUI.VerticalEdge`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.VerticalEdge"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VerticalEdge {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
}

/// `SwiftUI.VerticalEdge.Set`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.VerticalEdge.Set"))]
pub struct VerticalEdgeSet {
    pub(crate) absent: Absent,
}

impl Clone for VerticalEdgeSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl VerticalEdgeSet {
    /// `SwiftUI.VerticalEdge.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> i8 {
        match self.absent {}
    }

    /// `SwiftUI.VerticalEdge.Set.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: i8) -> VerticalEdgeSet {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.VerticalEdge.Set.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "top"))]
    pub fn top(platform: Platform) -> VerticalEdgeSet {
        platform.never()
    }

    /// `SwiftUI.VerticalEdge.Set.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottom"))]
    pub fn bottom(platform: Platform) -> VerticalEdgeSet {
        platform.never()
    }

    /// `SwiftUI.VerticalEdge.Set.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> VerticalEdgeSet {
        platform.never()
    }

    /// `SwiftUI.VerticalEdge.Set.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, e: VerticalEdge) -> VerticalEdgeSet {
        let _ = e;
        platform.never()
    }
}
