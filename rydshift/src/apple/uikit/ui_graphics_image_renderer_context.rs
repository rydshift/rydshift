// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIGraphicsImageRendererContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGraphicsImageRendererContext")
)]
pub struct UiGraphicsImageRendererContext {
    pub(crate) absent: Absent,
}

impl Clone for UiGraphicsImageRendererContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGraphicsImageRendererContext {
    /// The value as a `UIKit.UIGraphicsRendererContext`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_graphics_renderer_context(&self) -> UiGraphicsRendererContext {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIGraphicsImageRendererContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGraphicsImageRendererContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGraphicsImageRendererContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiGraphicsImageRendererContext {
    /// `UIKit.UIGraphicsImageRendererContext.currentImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentImage"))]
    pub fn current_image(&self) -> UiImage {
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRendererContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiGraphicsImageRendererContext {
        platform.never()
    }
}

/// `UIKit.UIGraphicsImageRendererFormat`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGraphicsImageRendererFormat")
)]
pub struct UiGraphicsImageRendererFormat {
    pub(crate) absent: Absent,
}

impl Clone for UiGraphicsImageRendererFormat {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGraphicsImageRendererFormat {
    /// The value as a `UIKit.UIGraphicsRendererFormat`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_graphics_renderer_format(&self) -> UiGraphicsRendererFormat {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIGraphicsImageRendererFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGraphicsImageRendererFormat> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGraphicsImageRendererFormat) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiGraphicsImageRendererFormat {
    /// `UIKit.UIGraphicsImageRendererFormat.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scale"))]
    pub fn scale(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIGraphicsImageRendererFormat.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scale", set))]
    pub fn set_scale(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRendererFormat.opaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opaque"))]
    pub fn opaque(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIGraphicsImageRendererFormat.opaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opaque", set))]
    pub fn set_opaque(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRendererFormat.supportsHighDynamicRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsHighDynamicRange"))]
    pub fn supports_high_dynamic_range(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRendererFormat.preferredRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredRange"))]
    pub fn preferred_range(&self) -> UiGraphicsImageRendererFormatRange {
        match self.absent {}
    }

    /// Sets `UIKit.UIGraphicsImageRendererFormat.preferredRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredRange", set))]
    pub fn set_preferred_range(&self, value: UiGraphicsImageRendererFormatRange) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRendererFormat.init(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(for:)"))]
    pub fn with_for(
        platform: Platform,
        trait_collection: &UiTraitCollection,
    ) -> UiGraphicsImageRendererFormat {
        let _ = trait_collection;
        platform.never()
    }

    /// `UIKit.UIGraphicsImageRendererFormat.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiGraphicsImageRendererFormat {
        platform.never()
    }
}

/// `UIKit.UIGraphicsImageRendererFormat.Range`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIGraphicsImageRendererFormat.Range")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiGraphicsImageRendererFormatRange(pub isize);

impl UiGraphicsImageRendererFormatRange {
    /// `UIKit.UIGraphicsImageRendererFormat.Range.unspecified`.
    pub const UNSPECIFIED: UiGraphicsImageRendererFormatRange =
        UiGraphicsImageRendererFormatRange(-1);

    /// `UIKit.UIGraphicsImageRendererFormat.Range.automatic`.
    pub const AUTOMATIC: UiGraphicsImageRendererFormatRange = UiGraphicsImageRendererFormatRange(0);

    /// `UIKit.UIGraphicsImageRendererFormat.Range.extended`.
    pub const EXTENDED: UiGraphicsImageRendererFormatRange = UiGraphicsImageRendererFormatRange(1);

    /// `UIKit.UIGraphicsImageRendererFormat.Range.standard`.
    pub const STANDARD: UiGraphicsImageRendererFormatRange = UiGraphicsImageRendererFormatRange(2);
}
