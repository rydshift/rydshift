// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFont {
    /// `UIKit.UIFont.labelFontSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "labelFontSize"))]
    pub fn label_font_size(platform: Platform) -> f64 {
        platform.never()
    }

    /// `UIKit.UIFont.buttonFontSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "buttonFontSize"))]
    pub fn button_font_size(platform: Platform) -> f64 {
        platform.never()
    }

    /// `UIKit.UIFont.smallSystemFontSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "smallSystemFontSize")
    )]
    pub fn small_system_font_size(platform: Platform) -> f64 {
        platform.never()
    }

    /// `UIKit.UIFont.systemFontSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemFontSize"))]
    pub fn system_font_size(platform: Platform) -> f64 {
        platform.never()
    }

    /// `UIKit.UIFont.preferredFont(forTextStyle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "preferredFont(forTextStyle:)")
    )]
    pub fn preferred_font_for_text_style(platform: Platform, style: &UiFontTextStyle) -> UiFont {
        let _ = style;
        platform.never()
    }

    /// `UIKit.UIFont.preferredFont(forTextStyle:compatibleWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "preferredFont(forTextStyle:compatibleWith:)")
    )]
    pub fn preferred_font_for_text_style_compatible_with(
        platform: Platform,
        style: &UiFontTextStyle,
        trait_collection: Option<&UiTraitCollection>,
    ) -> UiFont {
        let _ = (style, trait_collection);
        platform.never()
    }

    /// `UIKit.UIFont.init(name:size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:size:)"))]
    pub fn with_name_size(platform: Platform, font_name: &str, font_size: f64) -> Option<UiFont> {
        let _ = (font_name, font_size);
        platform.never()
    }

    /// `UIKit.UIFont.familyNames`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "familyNames"))]
    pub fn family_names(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `UIKit.UIFont.fontNames(forFamilyName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "fontNames(forFamilyName:)")
    )]
    pub fn font_names(platform: Platform, family_name: &str) -> Vec<String> {
        let _ = family_name;
        platform.never()
    }

    /// `UIKit.UIFont.systemFont(ofSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "systemFont(ofSize:)"))]
    pub fn system_font_of_size(platform: Platform, font_size: f64) -> UiFont {
        let _ = font_size;
        platform.never()
    }
}

impl UiFont {
    /// `UIKit.UIFont.boldSystemFont(ofSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "boldSystemFont(ofSize:)")
    )]
    pub fn bold_system_font(platform: Platform, font_size: f64) -> UiFont {
        let _ = font_size;
        platform.never()
    }

    /// `UIKit.UIFont.italicSystemFont(ofSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "italicSystemFont(ofSize:)")
    )]
    pub fn italic_system_font(platform: Platform, font_size: f64) -> UiFont {
        let _ = font_size;
        platform.never()
    }

    /// `UIKit.UIFont.systemFont(ofSize:weight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "systemFont(ofSize:weight:)")
    )]
    pub fn system_font_of_size_weight(
        platform: Platform,
        font_size: f64,
        weight: &UiFontWeight,
    ) -> UiFont {
        let _ = (font_size, weight);
        platform.never()
    }

    /// `UIKit.UIFont.monospacedDigitSystemFont(ofSize:weight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "monospacedDigitSystemFont(ofSize:weight:)")
    )]
    pub fn monospaced_digit_system_font(
        platform: Platform,
        font_size: f64,
        weight: &UiFontWeight,
    ) -> UiFont {
        let _ = (font_size, weight);
        platform.never()
    }

    /// `UIKit.UIFont.systemFont(ofSize:weight:width:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "systemFont(ofSize:weight:width:)")
    )]
    pub fn system_font_of_size_weight_width(
        platform: Platform,
        font_size: f64,
        weight: &UiFontWeight,
        width: &UiFontWidth,
    ) -> UiFont {
        let _ = (font_size, weight, width);
        platform.never()
    }

    /// `UIKit.UIFont.monospacedSystemFont(ofSize:weight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "monospacedSystemFont(ofSize:weight:)")
    )]
    pub fn monospaced_system_font(
        platform: Platform,
        font_size: f64,
        weight: &UiFontWeight,
    ) -> UiFont {
        let _ = (font_size, weight);
        platform.never()
    }

    /// `UIKit.UIFont.familyName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "familyName"))]
    pub fn family_name(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIFont.fontName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fontName"))]
    pub fn font_name(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIFont.pointSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pointSize"))]
    pub fn point_size(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIFont.ascender`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ascender"))]
    pub fn ascender(&self) -> f64 {
        match self.absent {}
    }
}
