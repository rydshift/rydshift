// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl EnvironmentValues {
    /// `SwiftUICore.EnvironmentValues.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Calendar {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&mut self, value: &Calendar) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> TimeZone {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&mut self, value: &TimeZone) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.horizontalSizeClass`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontalSizeClass"))]
    pub fn horizontal_size_class(&self) -> Option<UserInterfaceSizeClass> {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.horizontalSizeClass`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontalSizeClass", set))]
    pub fn set_horizontal_size_class(&mut self, value: Option<UserInterfaceSizeClass>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.verticalSizeClass`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalSizeClass"))]
    pub fn vertical_size_class(&self) -> Option<UserInterfaceSizeClass> {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.verticalSizeClass`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalSizeClass", set))]
    pub fn set_vertical_size_class(&mut self, value: Option<UserInterfaceSizeClass>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.accessibilityEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityEnabled"))]
    pub fn accessibility_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.accessibilityEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityEnabled", set))]
    pub fn set_accessibility_enabled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl EnvironmentValues {
    /// `SwiftUICore.EnvironmentValues.accessibilityDifferentiateWithoutColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityDifferentiateWithoutColor")
    )]
    pub fn accessibility_differentiate_without_color(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.accessibilityReduceTransparency`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityReduceTransparency")
    )]
    pub fn accessibility_reduce_transparency(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.accessibilityReduceMotion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityReduceMotion"))]
    pub fn accessibility_reduce_motion(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.accessibilityInvertColors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityInvertColors"))]
    pub fn accessibility_invert_colors(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.accessibilityShowBorders`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityShowBorders"))]
    pub fn accessibility_show_borders(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.accessibilityDimFlashingLights`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityDimFlashingLights")
    )]
    pub fn accessibility_dim_flashing_lights(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.accessibilityPlayAnimatedImages`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityPlayAnimatedImages")
    )]
    pub fn accessibility_play_animated_images(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.accessibilityReduceHighlightingEffects`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityReduceHighlightingEffects",
            available = "macOS 26.4, iOS 26.4, macCatalyst 26.4"
        )
    )]
    pub fn accessibility_reduce_highlighting_effects(&self, since: Since26_4) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.colorScheme`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorScheme"))]
    pub fn color_scheme(&self) -> ColorScheme {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.colorScheme`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorScheme", set))]
    pub fn set_color_scheme(&mut self, value: ColorScheme) {
        let _ = value;
        match self.absent {}
    }
}

impl EnvironmentValues {
    /// `SwiftUICore.EnvironmentValues.colorSchemeContrast`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSchemeContrast"))]
    pub fn color_scheme_contrast(&self) -> ColorSchemeContrast {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.isSceneCaptured`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isSceneCaptured",
            available = "iOS 18.0, macCatalyst 18.0",
            module = "SwiftUI"
        )
    )]
    pub fn is_scene_captured(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.isSceneCaptured`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isSceneCaptured",
            set,
            available = "iOS 18.0, macCatalyst 18.0",
            module = "SwiftUI"
        )
    )]
    pub fn set_is_scene_captured(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.isHoverEffectEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isHoverEffectEnabled",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn is_hover_effect_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.isHoverEffectEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isHoverEffectEnabled",
            set,
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn set_is_hover_effect_enabled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUICore.EventModifiers`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.EventModifiers")
)]
pub struct EventModifiers {
    pub(crate) absent: Absent,
}

impl Clone for EventModifiers {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
