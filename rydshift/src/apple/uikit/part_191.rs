// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiListContentConfigurationTextProperties {
    /// `UIKit.UIListContentConfiguration.TextProperties.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> UiFont {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&mut self, value: &UiFont) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> UiColor {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&mut self, value: &UiColor) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.colorTransformer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorTransformer"))]
    pub fn color_transformer(&self) -> Option<UiConfigurationColorTransformer> {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.colorTransformer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorTransformer", set))]
    pub fn set_color_transformer(&mut self, value: Option<&UiConfigurationColorTransformer>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.resolvedColor()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolvedColor()"))]
    pub fn resolved_color(&self) -> UiColor {
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> UiListContentConfigurationTextPropertiesTextAlignment {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&mut self, value: UiListContentConfigurationTextPropertiesTextAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode"))]
    pub fn line_break_mode(&self) -> NsLineBreakMode {
        match self.absent {}
    }
}
