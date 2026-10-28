// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIListContentConfiguration.ImageProperties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIListContentConfiguration.ImageProperties")
)]
pub struct UiListContentConfigurationImageProperties {
    pub(crate) absent: Absent,
}

impl Clone for UiListContentConfigurationImageProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiListContentConfigurationImageProperties {
    /// `UIKit.UIListContentConfiguration.ImageProperties.preferredSymbolConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSymbolConfiguration")
    )]
    pub fn preferred_symbol_configuration(&self) -> Option<UiImageSymbolConfiguration> {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.ImageProperties.preferredSymbolConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSymbolConfiguration", set)
    )]
    pub fn set_preferred_symbol_configuration(
        &mut self,
        value: Option<&UiImageSymbolConfiguration>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.ImageProperties.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.ImageProperties.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.ImageProperties.tintColorTransformer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColorTransformer"))]
    pub fn tint_color_transformer(&self) -> Option<UiConfigurationColorTransformer> {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.ImageProperties.tintColorTransformer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColorTransformer", set))]
    pub fn set_tint_color_transformer(&mut self, value: Option<&UiConfigurationColorTransformer>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.ImageProperties.resolvedTintColor(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolvedTintColor(for:)"))]
    pub fn resolved_tint_color(&self, tint_color: &UiColor) -> UiColor {
        let _ = tint_color;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.ImageProperties.cornerRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerRadius"))]
    pub fn corner_radius(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.ImageProperties.cornerRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerRadius", set))]
    pub fn set_corner_radius(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.ImageProperties.maximumSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumSize"))]
    pub fn maximum_size(&self) -> CgSize {
        match self.absent {}
    }
}

impl UiListContentConfigurationImageProperties {
    /// Sets `UIKit.UIListContentConfiguration.ImageProperties.maximumSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumSize", set))]
    pub fn set_maximum_size(&mut self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.ImageProperties.reservedLayoutSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reservedLayoutSize"))]
    pub fn reserved_layout_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.ImageProperties.reservedLayoutSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reservedLayoutSize", set))]
    pub fn set_reserved_layout_size(&mut self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.ImageProperties.accessibilityIgnoresInvertColors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityIgnoresInvertColors")
    )]
    pub fn accessibility_ignores_invert_colors(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.ImageProperties.accessibilityIgnoresInvertColors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityIgnoresInvertColors", set)
    )]
    pub fn set_accessibility_ignores_invert_colors(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.ImageProperties.strokeColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strokeColor"))]
    pub fn stroke_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.ImageProperties.strokeColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strokeColor", set))]
    pub fn set_stroke_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.ImageProperties.strokeColorTransformer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strokeColorTransformer"))]
    pub fn stroke_color_transformer(&self) -> Option<UiConfigurationColorTransformer> {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.ImageProperties.strokeColorTransformer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "strokeColorTransformer", set)
    )]
    pub fn set_stroke_color_transformer(
        &mut self,
        value: Option<&UiConfigurationColorTransformer>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.ImageProperties.resolvedStrokeColor(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolvedStrokeColor(for:)"))]
    pub fn resolved_stroke_color(&self, tint_color: &UiColor) -> UiColor {
        let _ = tint_color;
        match self.absent {}
    }
}

impl UiListContentConfigurationImageProperties {
    /// `UIKit.UIListContentConfiguration.ImageProperties.strokeWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strokeWidth"))]
    pub fn stroke_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.ImageProperties.strokeWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strokeWidth", set))]
    pub fn set_stroke_width(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.ImageProperties.standardDimension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standardDimension"))]
    pub fn standard_dimension(platform: Platform) -> f64 {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.ImageProperties.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.ImageProperties.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.ImageProperties.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `UIKit.UIListContentConfiguration.TextProperties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIListContentConfiguration.TextProperties")
)]
pub struct UiListContentConfigurationTextProperties {
    pub(crate) absent: Absent,
}

impl Clone for UiListContentConfigurationTextProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
