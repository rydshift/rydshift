// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
}

/// `UIKit.UIImage.SymbolScale`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIImage.SymbolScale"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiImageSymbolScale {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "small"))]
    Small,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "large"))]
    Large,
}

/// `UIKit.UIImage.SymbolWeight`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIImage.SymbolWeight"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiImageSymbolWeight {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ultraLight"))]
    UltraLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "thin"))]
    Thin,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "light"))]
    Light,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "semibold"))]
    Semibold,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bold"))]
    Bold,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "heavy"))]
    Heavy,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "black"))]
    Black,
}

/// `UIKit.UIImageView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIImageView", main_actor)
)]
pub struct UiImageView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiImageView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiImageView {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIImageView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiImageView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiImageView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
