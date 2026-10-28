// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiImageReaderConfiguration {
    /// `UIKit.UIImageReader.Configuration.prefersHighDynamicRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersHighDynamicRange"))]
    pub fn prefers_high_dynamic_range(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageReader.Configuration.prefersHighDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersHighDynamicRange", set)
    )]
    pub fn set_prefers_high_dynamic_range(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageReader.Configuration.preparesImagesForDisplay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preparesImagesForDisplay"))]
    pub fn prepares_images_for_display(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageReader.Configuration.preparesImagesForDisplay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preparesImagesForDisplay", set)
    )]
    pub fn set_prepares_images_for_display(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageReader.Configuration.preferredThumbnailSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredThumbnailSize"))]
    pub fn preferred_thumbnail_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageReader.Configuration.preferredThumbnailSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredThumbnailSize", set)
    )]
    pub fn set_preferred_thumbnail_size(&mut self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageReader.Configuration.pixelsPerInch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pixelsPerInch"))]
    pub fn pixels_per_inch(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageReader.Configuration.pixelsPerInch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pixelsPerInch", set))]
    pub fn set_pixels_per_inch(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageReader.Configuration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiImageReaderConfiguration {
        platform.never()
    }
}

/// `UIKit.UIImage.RenderingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIImage.RenderingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiImageRenderingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alwaysOriginal"))]
    AlwaysOriginal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alwaysTemplate"))]
    AlwaysTemplate,
}

/// `UIKit.UIImage.ResizingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIImage.ResizingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiImageResizingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tile"))]
    Tile,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "stretch"))]
    Stretch,
}

/// `UIKit.UIImage.SymbolConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIImage.SymbolConfiguration")
)]
pub struct UiImageSymbolConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiImageSymbolConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiImageSymbolConfiguration {
    /// The value as a `UIKit.UIImage.Configuration`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_image_configuration(&self) -> UiImageConfiguration {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIImage.SymbolConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiImageSymbolConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiImageSymbolConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
