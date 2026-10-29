// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl RoundedRectangle {
    /// `SwiftUICore.RoundedRectangle.cornerSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerSize"))]
    pub fn corner_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `SwiftUICore.RoundedRectangle.cornerSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerSize", set))]
    pub fn set_corner_size(&mut self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.RoundedRectangle.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> RoundedCornerStyle {
        match self.absent {}
    }

    /// Sets `SwiftUICore.RoundedRectangle.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&mut self, value: RoundedCornerStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.RoundedRectangle.init(cornerSize:style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cornerSize:style:)"))]
    pub fn with_corner_size_style(
        platform: Platform,
        corner_size: CgSize,
        style: RoundedCornerStyle,
    ) -> RoundedRectangle {
        let _ = (corner_size, style);
        platform.never()
    }

    /// `SwiftUICore.RoundedRectangle.init(cornerRadius:style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cornerRadius:style:)"))]
    pub fn with_corner_radius_style(
        platform: Platform,
        corner_radius: f64,
        style: RoundedCornerStyle,
    ) -> RoundedRectangle {
        let _ = (corner_radius, style);
        platform.never()
    }

    /// `SwiftUICore.RoundedRectangle.path(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(in:)"))]
    pub fn path(&self, rect: CgRect) -> Path {
        let _ = rect;
        match self.absent {}
    }
}

/// `SwiftUICore.SafeAreaRegions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.SafeAreaRegions")
)]
pub struct SafeAreaRegions {
    pub(crate) absent: Absent,
}

impl Clone for SafeAreaRegions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SafeAreaRegions {
    /// `SwiftUICore.SafeAreaRegions.container`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "container"))]
    pub fn container(platform: Platform) -> SafeAreaRegions {
        platform.never()
    }

    /// `SwiftUICore.SafeAreaRegions.keyboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "keyboard"))]
    pub fn keyboard(platform: Platform) -> SafeAreaRegions {
        platform.never()
    }

    /// `SwiftUICore.SafeAreaRegions.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> SafeAreaRegions {
        platform.never()
    }
}

/// `SwiftUICore.ScaleTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.ScaleTransition")
)]
pub struct ScaleTransition {
    pub(crate) absent: Absent,
}

impl Clone for ScaleTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScaleTransition {
    /// `SwiftUICore.ScaleTransition.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scale"))]
    pub fn scale(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ScaleTransition.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scale", set))]
    pub fn set_scale(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ScaleTransition.anchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchor"))]
    pub fn anchor(&self) -> UnitPoint {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ScaleTransition.anchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchor", set))]
    pub fn set_anchor(&mut self, value: &UnitPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ScaleTransition.init(_:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:anchor:)"))]
    pub fn with_anchor(platform: Platform, scale: f64, anchor: &UnitPoint) -> ScaleTransition {
        let _ = (scale, anchor);
        platform.never()
    }
}

/// `SwiftUI.SceneBuilder`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.SceneBuilder"))]
pub struct SceneBuilder {
    pub(crate) absent: Absent,
}

impl Clone for SceneBuilder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.SceneLaunchBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SceneLaunchBehavior", available = "macOS 15.0")
)]
pub struct SceneLaunchBehavior {
    pub(crate) absent: Absent,
}

impl Clone for SceneLaunchBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SceneLaunchBehavior {
    /// `SwiftUI.SceneLaunchBehavior.automatic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "automatic", available = "macOS 15.0")
    )]
    pub fn automatic(platform: Platform) -> SceneLaunchBehavior {
        platform.never()
    }

    /// `SwiftUI.SceneLaunchBehavior.presented`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "presented", available = "macOS 15.0")
    )]
    pub fn presented(platform: Platform) -> SceneLaunchBehavior {
        platform.never()
    }

    /// `SwiftUI.SceneLaunchBehavior.suppressed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "suppressed", available = "macOS 15.0")
    )]
    pub fn suppressed(platform: Platform) -> SceneLaunchBehavior {
        platform.never()
    }
}

/// `SwiftUI.ScenePadding`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ScenePadding"))]
pub struct ScenePadding {
    pub(crate) absent: Absent,
}

impl Clone for ScenePadding {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
