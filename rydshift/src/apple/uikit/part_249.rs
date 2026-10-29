// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiListContentConfigurationTextProperties {
    /// Sets `UIKit.UIListContentConfiguration.TextProperties.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode", set))]
    pub fn set_line_break_mode(&mut self, value: NsLineBreakMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.numberOfLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfLines"))]
    pub fn number_of_lines(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.numberOfLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfLines", set))]
    pub fn set_number_of_lines(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.adjustsFontSizeToFitWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "adjustsFontSizeToFitWidth"))]
    pub fn adjusts_font_size_to_fit_width(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.adjustsFontSizeToFitWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontSizeToFitWidth", set)
    )]
    pub fn set_adjusts_font_size_to_fit_width(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor"))]
    pub fn minimum_scale_factor(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor", set))]
    pub fn set_minimum_scale_factor(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation")
    )]
    pub fn allows_default_tightening_for_truncation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation", set)
    )]
    pub fn set_allows_default_tightening_for_truncation(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.adjustsFontForContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontForContentSizeCategory")
    )]
    pub fn adjusts_font_for_content_size_category(&self) -> bool {
        match self.absent {}
    }
}

impl UiListContentConfigurationTextProperties {
    /// Sets `UIKit.UIListContentConfiguration.TextProperties.adjustsFontForContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontForContentSizeCategory", set)
    )]
    pub fn set_adjusts_font_for_content_size_category(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.showsExpansionTextWhenTruncated`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsExpansionTextWhenTruncated")
    )]
    pub fn shows_expansion_text_when_truncated(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.showsExpansionTextWhenTruncated`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsExpansionTextWhenTruncated", set)
    )]
    pub fn set_shows_expansion_text_when_truncated(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform"))]
    pub fn transform(&self) -> UiListContentConfigurationTextPropertiesTextTransform {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform", set))]
    pub fn set_transform(&mut self, value: UiListContentConfigurationTextPropertiesTextTransform) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}
