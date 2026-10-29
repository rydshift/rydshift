// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.PointerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PointerStyle", available = "macOS 15.0")
)]
pub struct PointerStyle {
    pub(crate) absent: Absent,
}

impl Clone for PointerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PointerStyle {
    /// `SwiftUI.PointerStyle.default`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "default", available = "macOS 15.0")
    )]
    pub fn default(platform: Platform) -> PointerStyle {
        platform.never()
    }

    /// `SwiftUI.PointerStyle.horizontalText`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "horizontalText", available = "macOS 15.0")
    )]
    pub fn horizontal_text(platform: Platform) -> PointerStyle {
        platform.never()
    }

    /// `SwiftUI.PointerStyle.verticalText`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "verticalText", available = "macOS 15.0")
    )]
    pub fn vertical_text(platform: Platform) -> PointerStyle {
        platform.never()
    }

    /// `SwiftUI.PointerStyle.rectSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "rectSelection", available = "macOS 15.0")
    )]
    pub fn rect_selection(platform: Platform) -> PointerStyle {
        platform.never()
    }

    /// `SwiftUI.PointerStyle.grabIdle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "grabIdle", available = "macOS 15.0")
    )]
    pub fn grab_idle(platform: Platform) -> PointerStyle {
        platform.never()
    }

    /// `SwiftUI.PointerStyle.grabActive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "grabActive", available = "macOS 15.0")
    )]
    pub fn grab_active(platform: Platform) -> PointerStyle {
        platform.never()
    }

    /// `SwiftUI.PointerStyle.link`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "link", available = "macOS 15.0")
    )]
    pub fn link(platform: Platform) -> PointerStyle {
        platform.never()
    }

    /// `SwiftUI.PointerStyle.zoomIn`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "zoomIn", available = "macOS 15.0")
    )]
    pub fn zoom_in(platform: Platform) -> PointerStyle {
        platform.never()
    }

    /// `SwiftUI.PointerStyle.zoomOut`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "zoomOut", available = "macOS 15.0")
    )]
    pub fn zoom_out(platform: Platform) -> PointerStyle {
        platform.never()
    }

    /// `SwiftUI.PointerStyle.columnResize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "columnResize", available = "macOS 15.0")
    )]
    pub fn column_resize(platform: Platform) -> PointerStyle {
        platform.never()
    }
}

impl PointerStyle {
    /// `SwiftUI.PointerStyle.columnResize(directions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "columnResize(directions:)",
            available = "macOS 15.0"
        )
    )]
    pub fn column_resize_directions(
        platform: Platform,
        directions: &HorizontalDirectionSet,
    ) -> PointerStyle {
        let _ = directions;
        platform.never()
    }

    /// `SwiftUI.PointerStyle.rowResize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "rowResize", available = "macOS 15.0")
    )]
    pub fn row_resize(platform: Platform) -> PointerStyle {
        platform.never()
    }

    /// `SwiftUI.PointerStyle.rowResize(directions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "rowResize(directions:)", available = "macOS 15.0")
    )]
    pub fn row_resize_directions(
        platform: Platform,
        directions: &VerticalDirectionSet,
    ) -> PointerStyle {
        let _ = directions;
        platform.never()
    }

    /// `SwiftUI.PointerStyle.image(_:hotSpot:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "image(_:hotSpot:)", available = "macOS 15.0")
    )]
    pub fn image(platform: Platform, image: &Image, hot_spot: &UnitPoint) -> PointerStyle {
        let _ = (image, hot_spot);
        platform.never()
    }
}

/// `SwiftUICore.PreferredColorSchemeKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.PreferredColorSchemeKey")
)]
pub struct PreferredColorSchemeKey {
    pub(crate) absent: Absent,
}

impl Clone for PreferredColorSchemeKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.PresentationAdaptation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PresentationAdaptation")
)]
pub struct PresentationAdaptation {
    pub(crate) absent: Absent,
}

impl Clone for PresentationAdaptation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PresentationAdaptation {
    /// `SwiftUI.PresentationAdaptation.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> PresentationAdaptation {
        platform.never()
    }

    /// `SwiftUI.PresentationAdaptation.none`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "none"))]
    pub fn none(platform: Platform) -> PresentationAdaptation {
        platform.never()
    }

    /// `SwiftUI.PresentationAdaptation.popover`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "popover"))]
    pub fn popover(platform: Platform) -> PresentationAdaptation {
        platform.never()
    }

    /// `SwiftUI.PresentationAdaptation.sheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sheet"))]
    pub fn sheet(platform: Platform) -> PresentationAdaptation {
        platform.never()
    }

    /// `SwiftUI.PresentationAdaptation.fullScreenCover`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fullScreenCover"))]
    pub fn full_screen_cover(platform: Platform) -> PresentationAdaptation {
        platform.never()
    }
}
