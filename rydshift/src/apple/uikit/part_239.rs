// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiListContentConfiguration {
    /// Sets `UIKit.UIListContentConfiguration.imageToTextPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageToTextPadding", set))]
    pub fn set_image_to_text_padding(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.textToSecondaryTextHorizontalPadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textToSecondaryTextHorizontalPadding")
    )]
    pub fn text_to_secondary_text_horizontal_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.textToSecondaryTextHorizontalPadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textToSecondaryTextHorizontalPadding", set)
    )]
    pub fn set_text_to_secondary_text_horizontal_padding(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.textToSecondaryTextVerticalPadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textToSecondaryTextVerticalPadding")
    )]
    pub fn text_to_secondary_text_vertical_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.textToSecondaryTextVerticalPadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textToSecondaryTextVerticalPadding", set)
    )]
    pub fn set_text_to_secondary_text_vertical_padding(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha"))]
    pub fn alpha(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha", set))]
    pub fn set_alpha(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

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
