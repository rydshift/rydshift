// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiImageSymbolConfiguration {
    /// `UIKit.UIImage.SymbolConfiguration.unspecified`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unspecified"))]
    pub fn unspecified(platform: Platform) -> UiImageSymbolConfiguration {
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.init(scale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(scale:)"))]
    pub fn with_scale(platform: Platform, scale: UiImageSymbolScale) -> UiImageSymbolConfiguration {
        let _ = scale;
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.init(pointSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(pointSize:)"))]
    pub fn with_point_size(platform: Platform, point_size: f64) -> UiImageSymbolConfiguration {
        let _ = point_size;
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.init(weight:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(weight:)"))]
    pub fn with_weight(
        platform: Platform,
        weight: UiImageSymbolWeight,
    ) -> UiImageSymbolConfiguration {
        let _ = weight;
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.init(pointSize:weight:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(pointSize:weight:)"))]
    pub fn with_point_size_weight(
        platform: Platform,
        point_size: f64,
        weight: UiImageSymbolWeight,
    ) -> UiImageSymbolConfiguration {
        let _ = (point_size, weight);
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.init(pointSize:weight:scale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(pointSize:weight:scale:)"))]
    pub fn with_point_size_weight_scale(
        platform: Platform,
        point_size: f64,
        weight: UiImageSymbolWeight,
        scale: UiImageSymbolScale,
    ) -> UiImageSymbolConfiguration {
        let _ = (point_size, weight, scale);
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.init(textStyle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textStyle:)"))]
    pub fn with_text_style(
        platform: Platform,
        text_style: &UiFontTextStyle,
    ) -> UiImageSymbolConfiguration {
        let _ = text_style;
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.init(textStyle:scale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textStyle:scale:)"))]
    pub fn with_text_style_scale(
        platform: Platform,
        text_style: &UiFontTextStyle,
        scale: UiImageSymbolScale,
    ) -> UiImageSymbolConfiguration {
        let _ = (text_style, scale);
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.init(font:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(font:)"))]
    pub fn with_font(platform: Platform, font: &UiFont) -> UiImageSymbolConfiguration {
        let _ = font;
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.init(font:scale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(font:scale:)"))]
    pub fn with_font_scale(
        platform: Platform,
        font: &UiFont,
        scale: UiImageSymbolScale,
    ) -> UiImageSymbolConfiguration {
        let _ = (font, scale);
        platform.never()
    }
}

impl UiImageSymbolConfiguration {
    /// `UIKit.UIImage.SymbolConfiguration.init(hierarchicalColor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(hierarchicalColor:)"))]
    pub fn with_hierarchical_color(
        platform: Platform,
        hierarchical_color: &UiColor,
    ) -> UiImageSymbolConfiguration {
        let _ = hierarchical_color;
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.init(paletteColors:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(paletteColors:)"))]
    pub fn with_palette_colors(
        platform: Platform,
        palette_colors: &[&UiColor],
    ) -> UiImageSymbolConfiguration {
        let _ = palette_colors;
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.preferringMulticolor()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "preferringMulticolor()")
    )]
    pub fn preferring_multicolor(platform: Platform) -> UiImageSymbolConfiguration {
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.preferringMonochrome()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "preferringMonochrome()")
    )]
    pub fn preferring_monochrome(platform: Platform) -> UiImageSymbolConfiguration {
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.configurationWithoutTextStyle()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "configurationWithoutTextStyle()")
    )]
    pub fn configuration_without_text_style(&self) -> UiImageSymbolConfiguration {
        match self.absent {}
    }

    /// `UIKit.UIImage.SymbolConfiguration.configurationWithoutScale()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "configurationWithoutScale()"))]
    pub fn configuration_without_scale(&self) -> UiImageSymbolConfiguration {
        match self.absent {}
    }

    /// `UIKit.UIImage.SymbolConfiguration.configurationWithoutWeight()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "configurationWithoutWeight()")
    )]
    pub fn configuration_without_weight(&self) -> UiImageSymbolConfiguration {
        match self.absent {}
    }

    /// `UIKit.UIImage.SymbolConfiguration.configurationWithoutPointSizeAndWeight()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "configurationWithoutPointSizeAndWeight()")
    )]
    pub fn configuration_without_point_size_and_weight(&self) -> UiImageSymbolConfiguration {
        match self.absent {}
    }

    /// `UIKit.UIImage.SymbolConfiguration.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, other_configuration: Option<&UiImageSymbolConfiguration>) -> bool {
        let _ = other_configuration;
        match self.absent {}
    }

    /// `UIKit.UIImage.SymbolConfiguration.init(traitCollection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(traitCollection:)"))]
    pub fn with_trait_collection(
        platform: Platform,
        trait_collection: Option<&UiTraitCollection>,
    ) -> UiImageSymbolConfiguration {
        let _ = trait_collection;
        platform.never()
    }
}

impl UiImageSymbolConfiguration {
    /// `UIKit.UIImage.SymbolConfiguration.init(locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(locale:)"))]
    pub fn with_locale(platform: Platform, locale: Option<&Locale>) -> UiImageSymbolConfiguration {
        let _ = locale;
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UiImageSymbolConfiguration> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiImageSymbolConfiguration {
        platform.never()
    }
}

/// `UIKit.UIImage.SymbolScale`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIImage.SymbolScale"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiImageSymbolScale(pub isize);

impl UiImageSymbolScale {
    /// `UIKit.UIImage.SymbolScale.default`.
    pub const DEFAULT: UiImageSymbolScale = UiImageSymbolScale(-1);

    /// `UIKit.UIImage.SymbolScale.unspecified`.
    pub const UNSPECIFIED: UiImageSymbolScale = UiImageSymbolScale(0);

    /// `UIKit.UIImage.SymbolScale.small`.
    pub const SMALL: UiImageSymbolScale = UiImageSymbolScale(1);

    /// `UIKit.UIImage.SymbolScale.medium`.
    pub const MEDIUM: UiImageSymbolScale = UiImageSymbolScale(2);

    /// `UIKit.UIImage.SymbolScale.large`.
    pub const LARGE: UiImageSymbolScale = UiImageSymbolScale(3);
}
