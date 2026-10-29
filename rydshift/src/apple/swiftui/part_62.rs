// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ListItemTint {
    /// `SwiftUI.ListItemTint.fixed(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fixed(_:)"))]
    pub fn fixed(platform: Platform, tint: &Color) -> ListItemTint {
        let _ = tint;
        platform.never()
    }

    /// `SwiftUI.ListItemTint.preferred(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "preferred(_:)"))]
    pub fn preferred(platform: Platform, tint: &Color) -> ListItemTint {
        let _ = tint;
        platform.never()
    }

    /// `SwiftUI.ListItemTint.monochrome`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "monochrome"))]
    pub fn monochrome(platform: Platform) -> ListItemTint {
        platform.never()
    }
}

/// `SwiftUI.ListSectionSpacing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.ListSectionSpacing",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct ListSectionSpacing {
    pub(crate) absent: Absent,
}

impl Clone for ListSectionSpacing {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ListSectionSpacing {
    /// `SwiftUI.ListSectionSpacing.default`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "default",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn default(platform: Platform) -> ListSectionSpacing {
        platform.never()
    }

    /// `SwiftUI.ListSectionSpacing.compact`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "compact",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn compact(platform: Platform) -> ListSectionSpacing {
        platform.never()
    }

    /// `SwiftUI.ListSectionSpacing.custom(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "custom(_:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn custom(platform: Platform, spacing: f64) -> ListSectionSpacing {
        let _ = spacing;
        platform.never()
    }
}

/// `SwiftUICore.LocalCoordinateSpace`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.LocalCoordinateSpace")
)]
pub struct LocalCoordinateSpace {
    pub(crate) absent: Absent,
}

impl Clone for LocalCoordinateSpace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LocalCoordinateSpace {
    /// `SwiftUICore.LocalCoordinateSpace.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> LocalCoordinateSpace {
        platform.never()
    }
}

/// `SwiftUICore.LocalizedStringKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.LocalizedStringKey")
)]
pub struct LocalizedStringKey {
    pub(crate) absent: Absent,
}

impl Clone for LocalizedStringKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LocalizedStringKey {
    /// `SwiftUICore.LocalizedStringKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, value: &str) -> LocalizedStringKey {
        let _ = value;
        platform.never()
    }

    /// `SwiftUICore.LocalizedStringKey.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> LocalizedStringKey {
        let _ = value;
        platform.never()
    }

    /// `SwiftUICore.LocalizedStringKey.init(stringInterpolation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringInterpolation:)"))]
    pub fn with_string_interpolation(
        platform: Platform,
        string_interpolation: &LocalizedStringKeyStringInterpolation,
    ) -> LocalizedStringKey {
        let _ = string_interpolation;
        platform.never()
    }
}

/// `SwiftUICore.LocalizedStringKey.StringInterpolation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.LocalizedStringKey.StringInterpolation")
)]
pub struct LocalizedStringKeyStringInterpolation {
    pub(crate) absent: Absent,
}

impl Clone for LocalizedStringKeyStringInterpolation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
