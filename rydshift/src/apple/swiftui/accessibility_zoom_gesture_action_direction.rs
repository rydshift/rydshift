// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.AccessibilityZoomGestureAction.Direction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUI.AccessibilityZoomGestureAction.Direction")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AccessibilityZoomGestureActionDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "zoomIn"))]
    ZoomIn,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "zoomOut"))]
    ZoomOut,
}

/// `SwiftUI.AccessoryBarActionButtonStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.AccessoryBarActionButtonStyle",
        available = "macOS 15.0"
    )
)]
pub struct AccessoryBarActionButtonStyle {
    pub(crate) absent: Absent,
}

impl Clone for AccessoryBarActionButtonStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessoryBarActionButtonStyle {
    /// `SwiftUI.AccessoryBarActionButtonStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> AccessoryBarActionButtonStyle {
        platform.never()
    }
}

/// `SwiftUI.AccessoryBarButtonStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.AccessoryBarButtonStyle",
        available = "macOS 15.0"
    )
)]
pub struct AccessoryBarButtonStyle {
    pub(crate) absent: Absent,
}

impl Clone for AccessoryBarButtonStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessoryBarButtonStyle {
    /// `SwiftUI.AccessoryBarButtonStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> AccessoryBarButtonStyle {
        platform.never()
    }
}

/// `SwiftUI.AccessoryCircularCapacityGaugeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessoryCircularCapacityGaugeStyle")
)]
pub struct AccessoryCircularCapacityGaugeStyle {
    pub(crate) absent: Absent,
}

impl Clone for AccessoryCircularCapacityGaugeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessoryCircularCapacityGaugeStyle {
    /// `SwiftUI.AccessoryCircularCapacityGaugeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> AccessoryCircularCapacityGaugeStyle {
        main.never()
    }
}

/// `SwiftUI.AccessoryCircularGaugeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessoryCircularGaugeStyle")
)]
pub struct AccessoryCircularGaugeStyle {
    pub(crate) absent: Absent,
}

impl Clone for AccessoryCircularGaugeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessoryCircularGaugeStyle {
    /// `SwiftUI.AccessoryCircularGaugeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> AccessoryCircularGaugeStyle {
        main.never()
    }
}

/// `SwiftUI.AccessoryLinearCapacityGaugeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessoryLinearCapacityGaugeStyle")
)]
pub struct AccessoryLinearCapacityGaugeStyle {
    pub(crate) absent: Absent,
}

impl Clone for AccessoryLinearCapacityGaugeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessoryLinearCapacityGaugeStyle {
    /// `SwiftUI.AccessoryLinearCapacityGaugeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> AccessoryLinearCapacityGaugeStyle {
        main.never()
    }
}

/// `SwiftUI.AccessoryLinearGaugeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessoryLinearGaugeStyle")
)]
pub struct AccessoryLinearGaugeStyle {
    pub(crate) absent: Absent,
}

impl Clone for AccessoryLinearGaugeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessoryLinearGaugeStyle {
    /// `SwiftUI.AccessoryLinearGaugeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> AccessoryLinearGaugeStyle {
        main.never()
    }
}

/// `SwiftUI.AdaptableTabBarPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AdaptableTabBarPlacement")
)]
pub struct AdaptableTabBarPlacement {
    pub(crate) absent: Absent,
}

impl Clone for AdaptableTabBarPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AdaptableTabBarPlacement {
    /// `SwiftUI.AdaptableTabBarPlacement.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> AdaptableTabBarPlacement {
        platform.never()
    }

    /// `SwiftUI.AdaptableTabBarPlacement.tabBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tabBar"))]
    pub fn tab_bar(platform: Platform) -> AdaptableTabBarPlacement {
        platform.never()
    }

    /// `SwiftUI.AdaptableTabBarPlacement.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.AdaptableTabBarPlacement.sidebar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "sidebar",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn sidebar(platform: Platform) -> AdaptableTabBarPlacement {
        platform.never()
    }
}

/// `SwiftUICore.Alignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Alignment"))]
pub struct Alignment {
    pub(crate) absent: Absent,
}

impl Clone for Alignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
