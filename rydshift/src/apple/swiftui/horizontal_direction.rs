// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.HorizontalDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.HorizontalDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HorizontalDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
}

/// `SwiftUI.HorizontalDirection.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.HorizontalDirection.Set")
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
    /// `SwiftUI.HorizontalDirection.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> i8 {
        match self.absent {}
    }

    /// `SwiftUI.HorizontalDirection.Set.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: i8) -> HorizontalDirectionSet {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.HorizontalDirection.Set.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leading"))]
    pub fn leading(platform: Platform) -> HorizontalDirectionSet {
        platform.never()
    }

    /// `SwiftUI.HorizontalDirection.Set.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trailing"))]
    pub fn trailing(platform: Platform) -> HorizontalDirectionSet {
        platform.never()
    }

    /// `SwiftUI.HorizontalDirection.Set.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> HorizontalDirectionSet {
        platform.never()
    }

    /// `SwiftUI.HorizontalDirection.Set.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, direction: HorizontalDirection) -> HorizontalDirectionSet {
        let _ = direction;
        platform.never()
    }
}

/// `SwiftUI.HorizontalEdge`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.HorizontalEdge"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HorizontalEdge {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
}

/// `SwiftUI.HorizontalEdge.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.HorizontalEdge.Set")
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
    /// `SwiftUI.HorizontalEdge.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> i8 {
        match self.absent {}
    }

    /// `SwiftUI.HorizontalEdge.Set.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: i8) -> HorizontalEdgeSet {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.HorizontalEdge.Set.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leading"))]
    pub fn leading(platform: Platform) -> HorizontalEdgeSet {
        platform.never()
    }

    /// `SwiftUI.HorizontalEdge.Set.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trailing"))]
    pub fn trailing(platform: Platform) -> HorizontalEdgeSet {
        platform.never()
    }

    /// `SwiftUI.HorizontalEdge.Set.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> HorizontalEdgeSet {
        platform.never()
    }

    /// `SwiftUI.HorizontalEdge.Set.init(_:)`.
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

/// `SwiftUI.IconOnlyLabelStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.IconOnlyLabelStyle")
)]
pub struct IconOnlyLabelStyle {
    pub(crate) absent: Absent,
}

impl Clone for IconOnlyLabelStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl IconOnlyLabelStyle {
    /// `SwiftUI.IconOnlyLabelStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> IconOnlyLabelStyle {
        platform.never()
    }

    /// `SwiftUI.IconOnlyLabelStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &LabelStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}
