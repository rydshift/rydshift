// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUICore.VerticalDirection.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.VerticalDirection.Set")
)]
pub struct VerticalDirectionSet {
    pub(crate) absent: Absent,
}

impl Clone for VerticalDirectionSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl VerticalDirectionSet {
    /// `SwiftUICore.VerticalDirection.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> i8 {
        match self.absent {}
    }

    /// `SwiftUICore.VerticalDirection.Set.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: i8) -> VerticalDirectionSet {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.VerticalDirection.Set.up`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "up"))]
    pub fn up(platform: Platform) -> VerticalDirectionSet {
        platform.never()
    }

    /// `SwiftUICore.VerticalDirection.Set.down`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "down"))]
    pub fn down(platform: Platform) -> VerticalDirectionSet {
        platform.never()
    }

    /// `SwiftUICore.VerticalDirection.Set.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> VerticalDirectionSet {
        platform.never()
    }

    /// `SwiftUICore.VerticalDirection.Set.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, direction: VerticalDirection) -> VerticalDirectionSet {
        let _ = direction;
        platform.never()
    }
}

/// `SwiftUICore.VerticalEdge`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.VerticalEdge"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VerticalEdge {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
}

/// `SwiftUICore.VerticalEdge.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.VerticalEdge.Set")
)]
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
    /// `SwiftUICore.VerticalEdge.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> i8 {
        match self.absent {}
    }

    /// `SwiftUICore.VerticalEdge.Set.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: i8) -> VerticalEdgeSet {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.VerticalEdge.Set.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "top"))]
    pub fn top(platform: Platform) -> VerticalEdgeSet {
        platform.never()
    }

    /// `SwiftUICore.VerticalEdge.Set.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottom"))]
    pub fn bottom(platform: Platform) -> VerticalEdgeSet {
        platform.never()
    }

    /// `SwiftUICore.VerticalEdge.Set.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> VerticalEdgeSet {
        platform.never()
    }

    /// `SwiftUICore.VerticalEdge.Set.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, e: VerticalEdge) -> VerticalEdgeSet {
        let _ = e;
        platform.never()
    }
}

/// `SwiftUI.ViewAlignedScrollTargetBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ViewAlignedScrollTargetBehavior")
)]
pub struct ViewAlignedScrollTargetBehavior {
    pub(crate) absent: Absent,
}

impl Clone for ViewAlignedScrollTargetBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ViewAlignedScrollTargetBehavior {
    /// `SwiftUI.ViewAlignedScrollTargetBehavior.init(limitBehavior:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(limitBehavior:)"))]
    pub fn with_limit_behavior(
        platform: Platform,
        limit_behavior: &ViewAlignedScrollTargetBehaviorLimitBehavior,
    ) -> ViewAlignedScrollTargetBehavior {
        let _ = limit_behavior;
        platform.never()
    }

    /// `SwiftUI.ViewAlignedScrollTargetBehavior.init(limitBehavior:anchor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(limitBehavior:anchor:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn with_limit_behavior_anchor(
        platform: Platform,
        since: Since26_0,
        limit_behavior: &ViewAlignedScrollTargetBehaviorLimitBehavior,
        anchor: Option<&UnitPoint>,
    ) -> ViewAlignedScrollTargetBehavior {
        let _ = (since, limit_behavior, anchor);
        platform.never()
    }

    /// `SwiftUI.ViewAlignedScrollTargetBehavior.init(anchor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(anchor:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn with_anchor(
        platform: Platform,
        since: Since26_0,
        anchor: Option<&UnitPoint>,
    ) -> ViewAlignedScrollTargetBehavior {
        let _ = (since, anchor);
        platform.never()
    }
}

/// `SwiftUI.ViewAlignedScrollTargetBehavior.LimitBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ViewAlignedScrollTargetBehavior.LimitBehavior")
)]
pub struct ViewAlignedScrollTargetBehaviorLimitBehavior {
    pub(crate) absent: Absent,
}

impl Clone for ViewAlignedScrollTargetBehaviorLimitBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
