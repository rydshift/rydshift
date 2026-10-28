// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSScreen`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSScreen"))]
pub struct NsScreen {
    pub(crate) absent: Absent,
}

impl Clone for NsScreen {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsScreen {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSScreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScreen> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScreen) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScreen {
    /// `AppKit.NSScreen.auxiliaryTopLeftArea`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "auxiliaryTopLeftArea"))]
    pub fn auxiliary_top_left_area(&self) -> Option<CgRect> {
        match self.absent {}
    }

    /// `AppKit.NSScreen.auxiliaryTopRightArea`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "auxiliaryTopRightArea"))]
    pub fn auxiliary_top_right_area(&self) -> Option<CgRect> {
        match self.absent {}
    }

    /// `AppKit.NSScreen.cgDirectDisplayID`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "cgDirectDisplayID", available = "macOS 26.0")
    )]
    pub fn cg_direct_display_id(&self, since: SinceMacos26_0) -> Option<u32> {
        let _ = since;
        match self.absent {}
    }

    /// `AppKit.NSScreen.screens`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "screens"))]
    pub fn screens(platform: Platform) -> Vec<NsScreen> {
        platform.never()
    }

    /// `AppKit.NSScreen.main`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "main"))]
    pub fn main(platform: Platform) -> Option<NsScreen> {
        platform.never()
    }

    /// `AppKit.NSScreen.deepest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "deepest"))]
    pub fn deepest(platform: Platform) -> Option<NsScreen> {
        platform.never()
    }

    /// `AppKit.NSScreen.screensHaveSeparateSpaces`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "screensHaveSeparateSpaces")
    )]
    pub fn screens_have_separate_spaces(platform: Platform) -> bool {
        platform.never()
    }

    /// `AppKit.NSScreen.depth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "depth"))]
    pub fn depth(&self) -> NsWindowDepth {
        match self.absent {}
    }

    /// `AppKit.NSScreen.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame"))]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSScreen.visibleFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibleFrame"))]
    pub fn visible_frame(&self) -> CgRect {
        match self.absent {}
    }
}

impl NsScreen {
    /// `AppKit.NSScreen.colorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpace"))]
    pub fn color_space(&self) -> Option<NsColorSpace> {
        match self.absent {}
    }

    /// `AppKit.NSScreen.canRepresent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "canRepresent(_:)"))]
    pub fn can_represent(&self, display_gamut: NsDisplayGamut) -> bool {
        let _ = display_gamut;
        match self.absent {}
    }

    /// `AppKit.NSScreen.convertRectToBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertRectToBacking(_:)"))]
    pub fn convert_rect_to_backing(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSScreen.convertRectFromBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertRectFromBacking(_:)"))]
    pub fn convert_rect_from_backing(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSScreen.backingScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backingScaleFactor"))]
    pub fn backing_scale_factor(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSScreen.localizedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedName"))]
    pub fn localized_name(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSScreen.safeAreaInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "safeAreaInsets"))]
    pub fn safe_area_insets(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// `AppKit.NSScreen.maximumExtendedDynamicRangeColorComponentValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumExtendedDynamicRangeColorComponentValue")
    )]
    pub fn maximum_extended_dynamic_range_color_component_value(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSScreen.maximumPotentialExtendedDynamicRangeColorComponentValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumPotentialExtendedDynamicRangeColorComponentValue")
    )]
    pub fn maximum_potential_extended_dynamic_range_color_component_value(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSScreen.maximumReferenceExtendedDynamicRangeColorComponentValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumReferenceExtendedDynamicRangeColorComponentValue")
    )]
    pub fn maximum_reference_extended_dynamic_range_color_component_value(&self) -> f64 {
        match self.absent {}
    }
}
