// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl HorizontalAlignment {
    /// `SwiftUICore.HorizontalAlignment.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leading"))]
    pub fn leading(platform: Platform) -> HorizontalAlignment {
        platform.never()
    }

    /// `SwiftUICore.HorizontalAlignment.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "center"))]
    pub fn center(platform: Platform) -> HorizontalAlignment {
        platform.never()
    }

    /// `SwiftUICore.HorizontalAlignment.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trailing"))]
    pub fn trailing(platform: Platform) -> HorizontalAlignment {
        platform.never()
    }

    /// `SwiftUICore.HorizontalAlignment.listRowSeparatorLeading`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "listRowSeparatorLeading")
    )]
    pub fn list_row_separator_leading(platform: Platform) -> HorizontalAlignment {
        platform.never()
    }

    /// `SwiftUICore.HorizontalAlignment.listRowSeparatorTrailing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "listRowSeparatorTrailing")
    )]
    pub fn list_row_separator_trailing(platform: Platform) -> HorizontalAlignment {
        platform.never()
    }
}

/// `SwiftUICore.HorizontalDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUICore.HorizontalDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HorizontalDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
}

/// `SwiftUICore.HorizontalDirection.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.HorizontalDirection.Set")
)]
pub struct HorizontalDirectionSet {
    pub(crate) absent: Absent,
}

impl Clone for HorizontalDirectionSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HorizontalDirectionSet {
    /// `SwiftUICore.HorizontalDirection.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> i8 {
        match self.absent {}
    }

    /// `SwiftUICore.HorizontalDirection.Set.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: i8) -> HorizontalDirectionSet {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.HorizontalDirection.Set.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leading"))]
    pub fn leading(platform: Platform) -> HorizontalDirectionSet {
        platform.never()
    }

    /// `SwiftUICore.HorizontalDirection.Set.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trailing"))]
    pub fn trailing(platform: Platform) -> HorizontalDirectionSet {
        platform.never()
    }

    /// `SwiftUICore.HorizontalDirection.Set.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> HorizontalDirectionSet {
        platform.never()
    }

    /// `SwiftUICore.HorizontalDirection.Set.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, direction: HorizontalDirection) -> HorizontalDirectionSet {
        let _ = direction;
        platform.never()
    }
}

/// `SwiftUICore.HorizontalEdge`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.HorizontalEdge"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HorizontalEdge {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
}

/// `SwiftUICore.HorizontalEdge.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.HorizontalEdge.Set")
)]
pub struct HorizontalEdgeSet {
    pub(crate) absent: Absent,
}

impl Clone for HorizontalEdgeSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HorizontalEdgeSet {
    /// `SwiftUICore.HorizontalEdge.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> i8 {
        match self.absent {}
    }

    /// `SwiftUICore.HorizontalEdge.Set.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: i8) -> HorizontalEdgeSet {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.HorizontalEdge.Set.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leading"))]
    pub fn leading(platform: Platform) -> HorizontalEdgeSet {
        platform.never()
    }

    /// `SwiftUICore.HorizontalEdge.Set.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trailing"))]
    pub fn trailing(platform: Platform) -> HorizontalEdgeSet {
        platform.never()
    }

    /// `SwiftUICore.HorizontalEdge.Set.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> HorizontalEdgeSet {
        platform.never()
    }

    /// `SwiftUICore.HorizontalEdge.Set.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, edge: HorizontalEdge) -> HorizontalEdgeSet {
        let _ = edge;
        platform.never()
    }
}

/// `SwiftUI.HoverEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.HoverEffect",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct HoverEffect {
    pub(crate) absent: Absent,
}

impl Clone for HoverEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HoverEffect {
    /// `SwiftUI.HoverEffect.automatic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "automatic",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn automatic(platform: Platform) -> HoverEffect {
        platform.never()
    }

    /// `SwiftUI.HoverEffect.highlight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "highlight",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn highlight(platform: Platform) -> HoverEffect {
        platform.never()
    }

    /// `SwiftUI.HoverEffect.lift`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "lift", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn lift(platform: Platform) -> HoverEffect {
        platform.never()
    }
}
