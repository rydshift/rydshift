// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AxisSet {
    /// `SwiftUICore.Axis.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> i8 {
        match self.absent {}
    }

    /// `SwiftUICore.Axis.Set.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: i8) -> AxisSet {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.Axis.Set.horizontal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "horizontal"))]
    pub fn horizontal(platform: Platform) -> AxisSet {
        platform.never()
    }

    /// `SwiftUICore.Axis.Set.vertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "vertical"))]
    pub fn vertical(platform: Platform) -> AxisSet {
        platform.never()
    }
}

/// `SwiftUICore.BackgroundProminence`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.BackgroundProminence")
)]
pub struct BackgroundProminence {
    pub(crate) absent: Absent,
}

impl Clone for BackgroundProminence {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BackgroundProminence {
    /// `SwiftUICore.BackgroundProminence.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> BackgroundProminence {
        platform.never()
    }

    /// `SwiftUICore.BackgroundProminence.increased`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "increased"))]
    pub fn increased(platform: Platform) -> BackgroundProminence {
        platform.never()
    }

    /// `SwiftUICore.BackgroundProminence.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.BackgroundStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.BackgroundStyle")
)]
pub struct BackgroundStyle {
    pub(crate) absent: Absent,
}

impl Clone for BackgroundStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BackgroundStyle {
    /// `SwiftUICore.BackgroundStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> BackgroundStyle {
        platform.never()
    }
}

/// `SwiftUI.BadgeProminence`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.BadgeProminence"))]
pub struct BadgeProminence {
    pub(crate) absent: Absent,
}

impl Clone for BadgeProminence {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BadgeProminence {
    /// `SwiftUI.BadgeProminence.decreased`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decreased"))]
    pub fn decreased(platform: Platform) -> BadgeProminence {
        platform.never()
    }

    /// `SwiftUI.BadgeProminence.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> BadgeProminence {
        platform.never()
    }

    /// `SwiftUI.BadgeProminence.increased`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "increased"))]
    pub fn increased(platform: Platform) -> BadgeProminence {
        platform.never()
    }

    /// `SwiftUI.BadgeProminence.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.BalancedNavigationSplitViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BalancedNavigationSplitViewStyle")
)]
pub struct BalancedNavigationSplitViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for BalancedNavigationSplitViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BalancedNavigationSplitViewStyle {
    /// `SwiftUI.BalancedNavigationSplitViewStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> BalancedNavigationSplitViewStyle {
        main.never()
    }
}

/// `SwiftUICore.BlendMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.BlendMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BlendMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "normal"))]
    Normal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "multiply"))]
    Multiply,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "screen"))]
    Screen,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "overlay"))]
    Overlay,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "darken"))]
    Darken,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lighten"))]
    Lighten,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "colorDodge"))]
    ColorDodge,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "colorBurn"))]
    ColorBurn,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "softLight"))]
    SoftLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hardLight"))]
    HardLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "difference"))]
    Difference,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "exclusion"))]
    Exclusion,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hue"))]
    Hue,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "saturation"))]
    Saturation,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "color"))]
    Color,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "luminosity"))]
    Luminosity,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sourceAtop"))]
    SourceAtop,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "destinationOver"))]
    DestinationOver,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "destinationOut"))]
    DestinationOut,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "plusDarker"))]
    PlusDarker,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "plusLighter"))]
    PlusLighter,
}

/// `SwiftUICore.BlurReplaceTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.BlurReplaceTransition")
)]
pub struct BlurReplaceTransition {
    pub(crate) absent: Absent,
}

impl Clone for BlurReplaceTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
